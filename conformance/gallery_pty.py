"""Exercise the public gallery targets on a real Unix pseudo-terminal."""
import errno
import fcntl
import os
import pty
import select
import signal
import shutil
import struct
import subprocess
import tempfile
import termios
import time
from pathlib import Path

TITLES = {
    1: "FlexBox Simple", 2: "FlexBox Horizontal", 3: "FlexBox with Table",
    6: "Nested Borders", 7: "Simple Borders", 8: "Fixed Row Heights",
    9: "Fixed Column Widths", 10: "Mixed Fixed/Dynamic", 11: "Cell Config",
    12: "Row Alignment", 13: "Mouse and Cursor",
}
DEMOS = tuple(TITLES)
ENTER_SCREEN = b"\x1b[?1049h"
LEAVE_SCREEN = b"\x1b[?1049l"


def resize(fd, columns, rows):
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, columns, 0, 0))


def read_until(fd, output, needle, start=0, timeout=15):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        if needle in output[start:]:
            return
        ready, _, _ = select.select([fd], [], [], max(0, end - time.monotonic()))
        if ready:
            try:
                data = os.read(fd, 65536)
            except OSError as error:
                if error.errno != errno.EIO:
                    raise
                break
            if not data:
                break
            output.extend(data)
            if needle in output[start:]:
                return
    raise AssertionError(f"missing terminal output {needle!r}: {bytes(output[-350:])!r}")


def verify(target, env):
    master, slave = pty.openpty()
    try:
        resize(slave, 80, 24)
        original = termios.tcgetattr(slave)
        output = bytearray()
        with subprocess.Popen(["make", target], env=env, stdin=slave, stdout=slave,
                              stderr=slave, start_new_session=True) as process:
            try:
                read_until(master, output, ENTER_SCREEN)
                if target == "demo":
                    read_until(master, output, b"Stickers demos")
                    start = len(output)
                    os.write(master, b" ")
                    read_until(master, output, b"Stickers: FlexBox Simple", start)
                    # Tab is the gallery's next-page binding, including after wrap.
                    for number in (*DEMOS[1:], DEMOS[0]):
                        start = len(output)
                        os.write(master, b"\t")
                        read_until(master, output, f"Stickers: {TITLES[number]}".encode(), start)
                else:
                    number = int(target.split("-")[1])
                    read_until(master, output, f"Stickers: {TITLES[number]}".encode())
                resize(slave, 63, 19)
                os.write(master, b"q")
                read_until(master, output, LEAVE_SCREEN)
                if process.wait(timeout=10):
                    raise AssertionError(f"{target} exited with {process.returncode}")
                if termios.tcgetattr(slave) != original:
                    raise AssertionError(f"{target} changed the caller's terminal settings")
            finally:
                if process.poll() is None:
                    os.killpg(process.pid, signal.SIGKILL)
        print(f"{target} passed", flush=True)
    finally:
        os.close(master)
        os.close(slave)


def main():
    with tempfile.TemporaryDirectory() as directory:
        # Cargo and make run the examples using the locked, prebuilt dependencies.
        # Whitelist search paths by individual tools so Go cannot enter via PATH.
        for name in ("cargo", "rustc", "rustup", "make", "sh", "cc", "ld"):
            binary = shutil.which(name)
            if binary:
                (Path(directory) / name).symlink_to(binary)
        env = dict(os.environ, PATH=directory, TERM="xterm-256color", CARGO_NET_OFFLINE="true")
        for target in ["demo", *(f"demo-{n}" for n in DEMOS)]:
            verify(target, env)


if __name__ == "__main__":
    main()
