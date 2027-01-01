#!/usr/bin/env python3
"""Package the locally built native Windows release. Does not access GitHub."""
from pathlib import Path
import hashlib
import shutil
import tomllib
from zipfile import ZipFile, ZIP_DEFLATED

root = Path(__file__).resolve().parent.parent
version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
short = version.removesuffix(".0") if version.count(".") == 2 else version
src = root / "target/x86_64-pc-windows-gnu/release/brudan-viewer.exe"
if not src.is_file() or src.read_bytes()[:2] != b"MZ":
    raise SystemExit("Build the Windows GNU release first (see BUILD.md).")
dist = root / "dist"
dist.mkdir(exist_ok=True)
exe = dist / "BroodanViewer.exe"
shutil.copyfile(src, exe)
archive = dist / f"BroodanViewer-v{short}-portable-x64.zip"
entries = [
    (exe, "BroodanViewer.exe"),
    (root / "docs/USER_GUIDE_UK.txt", "ПРОЧИТАЙ.txt"),
    (root / "res/notices.zip", "ThirdParty.zip"),
    (root / "LICENSE", "LICENSE"),
    (root / "THIRD_PARTY_NOTICES.md", "THIRD_PARTY_NOTICES.md"),
]
with ZipFile(archive, "w", ZIP_DEFLATED, compresslevel=9) as z:
    for path, name in entries:
        z.write(path, name)
with ZipFile(archive) as z:
    assert z.testzip() is None
    for path, name in entries:
        assert z.read(name) == path.read_bytes()
for path in (exe, archive):
    print(f"{path.name}: {path.stat().st_size} bytes, SHA-256 {hashlib.sha256(path.read_bytes()).hexdigest()}")
