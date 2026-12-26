"""Check real terminal input, declarations, and restoration after an application error."""
import os
import pty
import signal
import subprocess
import sys
import termios
from gallery_pty import ENTER_SCREEN, LEAVE_SCREEN, read_until, resize


def exercise(executable, fail):
    master, slave = pty.openpty()
    try:
        resize(slave, 70, 20)
        original = termios.tcgetattr(slave)
        env = dict(os.environ, TERM="xterm-256color")
        if fail:
            env["ALBIREO_EXPECT_DRAW_ERROR"] = "1"
        with subprocess.Popen([executable, "--exact", "terminal_probe", "--ignored", "--nocapture"],
                              stdin=slave, stdout=slave, stderr=slave, env=env,
                              start_new_session=True) as process:
            try:
                out = bytearray()
                for expected in [ENTER_SCREEN, b"\x1b]11;?\x07", b"\x1b]52;c;RHJhY3VsYQ==\x07",
                                 b"\x1b[?1004h", b"\x1b[?1002h", b"\x1b]9;4;1;42\x07"]:
                    read_until(master, out, expected)
                def interaction(request, result):
                    start = len(out)
                    os.write(master, request)
                    read_until(master, out, result, start)
                interaction(b"\x1b]11;rgb:ffff/ffff/ffff\x07", b"background-false")
                interaction(b"\x1b]11;rgb:0/0/0\x1b\\", b"background-true")
                interaction(b"k", b"typed-k")
                interaction(b"\x1b[O", b"focus-lost")
                interaction(b"\x1b[<0;7;5M", b"mouse-6-4")
                start = len(out)
                resize(slave, 47, 16)
                os.killpg(process.pid, signal.SIGWINCH)
                read_until(master, out, b"size-47-16", start)
                interaction(b"f" if fail else b"q", LEAVE_SCREEN)
                for expected in [b"\x1b[?1004l", b"\x1b[?1002l", b"\x1b]110\x07", b"\x1b]111\x07",
                                 b"\x1b]9;4;0;0\x07", b"\x1b[?25h"]:
                    read_until(master, out, expected)
                if process.wait(timeout=5) or termios.tcgetattr(slave) != original:
                    raise AssertionError("terminal probe failed or left the terminal in raw mode")
            finally:
                if process.poll() is None:
                    os.killpg(process.pid, signal.SIGKILL)
    finally:
        os.close(master)
        os.close(slave)


if __name__ == "__main__":
    for fail in [False, True]:
        exercise(sys.argv[1], fail)
