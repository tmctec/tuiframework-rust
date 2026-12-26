#!/usr/bin/env python3
"""Exercise the crate as an offline external client and challenge the parity comparator."""

import json
import os
from pathlib import Path
import pty
import re
import shutil
import subprocess
import sys
import tempfile

from gallery_pty import LEAVE_SCREEN, read_until, resize

BASE = Path(__file__).resolve().parent
ROOT = BASE.parent


def main():
    with tempfile.TemporaryDirectory(prefix="albireo-consumer-") as directory:
        work = Path(directory)
        project = work/"consumer"
        (project/"src").mkdir(parents=True)
        manifest = '[package]\nname = "consumer"\nversion = "0.0.0"\nedition = "2021"\n'
        manifest += f'\n[dependencies]\ntuiframework-rust = {{ path = {json.dumps(str(ROOT))} }}\n'
        (project/"Cargo.toml").write_text(manifest)
        shutil.copy(ROOT/"examples/headless.rs", project/"src/main.rs")
        shutil.copy(ROOT/"Cargo.lock", project/"Cargo.lock")
        # Give Cargo the host's linker, platform SDK tools, and Rust toolchain only.
        path = work/"tools"
        path.mkdir()
        for name in ("cargo", "rustc", "rustdoc", "cc", "clang", "ld", "ar", "as", "xcrun", "dsymutil", "strip"):
            found = shutil.which(name)
            if found:
                (path/name).symlink_to(found)
        env = {**os.environ, "PATH": str(path)}
        assert shutil.which("go", path=str(path)) is None
        subprocess.run(["cargo","build","--offline"], cwd=project, env=env, check=True)
        target = Path(env.get("CARGO_TARGET_DIR", project/"target"))
        result = subprocess.check_output([target/"debug/consumer"], cwd=project, env=env, text=True)
        if result != "ready\n":
            raise RuntimeError(f"unexpected consumer output: {result!r}")
        readme = (ROOT/"README.md").read_text()
        dep = re.search(r"^```toml\n(.*?)\n```$", readme, re.M | re.S)[1]
        example = re.search(r"^```rust\n(.*?)\n```$", readme, re.M | re.S)[1]
        (work/"tuiframework-rust").symlink_to(ROOT, target_is_directory=True)
        (project/"Cargo.toml").write_text(manifest.split("[dependencies]")[0] + dep + "\n")
        (project/"src/main.rs").write_text(example + "\n")
        subprocess.run(["cargo", "build", "--offline"], cwd=project, env=env, check=True)
        master, slave = pty.openpty()
        try:
            resize(slave, 80, 24)
            child = subprocess.Popen([target/"debug/consumer"], cwd=project, env=dict(env, TERM="xterm-256color"),
                                     stdin=slave, stdout=slave, stderr=slave, start_new_session=True)
            try:
                screen = bytearray()
                read_until(master, screen, b"Ready")
                os.write(master, b"\x03")
                read_until(master, screen, LEAVE_SCREEN)
                if child.wait(timeout=10):
                    raise RuntimeError("README application did not exit successfully")
            finally:
                if child.poll() is None:
                    child.kill()
                    child.wait()
        finally:
            os.close(master)
            os.close(slave)
        fixture = BASE/"fixtures/framework.json"
        original = json.loads(fixture.read_text())
        original[0]["state"]["hit_left"] = not original[0]["state"]["hit_left"]
        original[0]["frame"][0][0]["s"] = "!"
        mismatch = work/"mismatch.json"
        mismatch.write_text(json.dumps(original))
        compare = [sys.executable, str(BASE/"compare.py"), str(fixture)]
        subprocess.run([*compare, str(fixture)], check=True)
        challenged = subprocess.run([*compare, str(mismatch)], capture_output=True, text=True)
        if challenged.returncode != 1 or not all(k in challenged.stderr for k in (".state.hit_left", ".frame[0][0].s")):
            raise RuntimeError(f"comparator failed to detect both injected errors: {challenged}")
        print(challenged.stderr, end="")
        print("External consumer passed with Go absent from PATH.")


if __name__ == "__main__":
    main()
