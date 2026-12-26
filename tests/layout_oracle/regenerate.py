"""Capture layout inputs and visible output from tests in the pinned Stickers archive."""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "conformance"))
from regenerate import archive, go, STICKERS

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stickers", type=Path, required=True)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    records = {}
    with tempfile.TemporaryDirectory(prefix="stickers-layout-") as directory:
        work = Path(directory)
        source = work / "stickers"
        archive(args.stickers, STICKERS, source)
        flex = source / "flexbox"
        shutil.copy(HERE / "capture.go", flex / "render_observer.go")
        for filename, box, observer in [("flexbox.go","FlexBox","observeVertical"),("horizontal_flexbox.go","HorizontalFlexBox","observeHorizontal")]:
            p = flex / filename
            text = p.read_text()
            signature = f"func (b *{box}) Render() string {{"
            assert text.count(signature) == 1
            p.write_text(text.replace(signature, signature + f"\n\tdefer {observer}(b)"))
        cell_test = flex / "cell_test.go"
        statement = "return c.render(inherited{}).lines"
        body = cell_test.read_text()
        assert body.count(statement) == 1
        cell_test.write_text(body.replace(statement,"out := c.render(inherited{}).lines; observeCell(c,out); return out"))
        binary = work / "oracle"
        env = {**os.environ,"GOWORK":"off","GOFLAGS":"-mod=readonly"}
        subprocess.run(["go","test","-c","-o",str(binary),"./flexbox"],cwd=source,env=env,check=True)
        with (ROOT/"conformance/fixtures/stickers-inventory.tsv").open() as f:
            tests = [(r["symbol"],r["source"].split(":")[0]) for r in csv.DictReader(f,delimiter="\t") if r["package"]=="flexbox" and r["kind"] in {"test","example"}]
        for name, file in tests:
            out = work / "frames.jsonl"
            out.unlink(missing_ok=True)
            subprocess.run([str(binary),"-test.run","^"+name+"$"],cwd=source,env={**env,"LAYOUT_OBSERVATIONS":str(out),"LAYOUT_STYLES":"yes" if file=="flexbox/style_test.go" else ""},stdout=subprocess.DEVNULL,check=True)
            if not out.exists(): continue
            # Sample randomized and combinatorial cases reproducibly, independent of Go map traversal.
            inputs = sorted(set(out.read_text().splitlines()), key=lambda line: hashlib.sha256(line.encode()).digest())
            records[name]=[json.loads(line) for line in inputs[:8]]
        data = "\n".join(json.dumps([name, records[name]], ensure_ascii=False,separators=(",",":")) for name in sorted(records))+"\n"
        destination = HERE / "frames.jsonl"
        if args.check:
            if destination.read_text()!=data: raise RuntimeError("Stickers layout observation mismatch")
        else: destination.write_text(data)
        demo_probe = source/"example"/"layout-behavior"
        demo_probe.mkdir()
        shutil.copy(HERE/"demos.go",demo_probe)
        shutil.copy(ROOT/"conformance/reference/screen.go",demo_probe)
        samples=json.loads(go(["run","./layout-behavior"],source/"example"))
        demo_data = "\n".join(json.dumps(case,ensure_ascii=False,separators=(",",":")) for case in samples) + "\n"
        demo_path = HERE/"demos.jsonl"
        if args.check:
            if demo_path.read_text()!=demo_data: raise RuntimeError("Stickers demo observation mismatch")
        else: demo_path.write_text(demo_data)
        print(f"{len(samples)} additional demo interactions")
        print(f"{len(records)} source tests/examples; {sum(map(len,records.values()))} distinct reference renders")

if __name__=="__main__": main()
