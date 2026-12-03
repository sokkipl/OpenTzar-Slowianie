"""Assemble the private native editor sources in a fresh directory.

Usage: python scripts/assemble_editor_wmp.py PATH
Then run cargo build --locked --release --bin retzar in PATH/src.
"""
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys
import zipfile

repo = Path(__file__).resolve().parents[1]
target = Path(sys.argv[1]).resolve()
archives = [
    ("OpenTzar_TEST19_CMD_ZRODLA.zip", "69b01cb5d79ad50bf8c9a3cef0c2cc578ff696963e7e4796ea1d260c0136af97", target),
    ("fixes/test20-update.zip", None, target),
    ("OpenTzar_Chlop_Slowian_kandydat.zip", "ba5ba09ff1a6df10193b5be5a7fa575e3e3cfcc8f02841c94f0fc4a521cb575c", target / "peon"),
]
target.mkdir(parents=True, exist_ok=False)
for name, expected, destination in archives:
    path = repo / name
    if expected and hashlib.sha256(path.read_bytes()).hexdigest() != expected:
        raise ValueError(f"Unexpected source archive: {name}")
    with zipfile.ZipFile(path) as source:
        source.extractall(destination)
engine = target / "src"
shutil.copytree(repo / "fixes/test20.1/src", engine / "src", dirs_exist_ok=True)
peon = target / "peon"
for args in [
    [peon / "apply.py", engine],
    [peon / "apply.py", engine, "--apply"],
    [repo / "scripts/verify_editor_worker.py", engine, peon],
    [repo / "scripts/install_native_editor.py", engine],
]:
    subprocess.run([sys.executable, *args], check=True)
