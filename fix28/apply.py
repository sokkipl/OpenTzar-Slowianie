from pathlib import Path
import hashlib, json, subprocess, base64, gzip
here=Path(__file__).parent
root=Path("build-editor/src")
records=json.loads((here/"manifest.json").read_text())
raw=gzip.decompress(base64.b64decode("".join(p.read_text().strip() for p in sorted(here.glob("patch.*.b64"))),validate=True))
sha=lambda b:hashlib.sha256(b).hexdigest()
expected={r["path"] for r in records}
assert expected=={l[6:].decode() for l in raw.splitlines() if l.startswith(b"+++ b/")}
for r in records:
 n=r["path"]; p=root/n
 assert n.startswith("src/") and n.endswith(".rs") and ".." not in Path(n).parts
 data=p.read_bytes().replace(b"\r\n",b"\n")
 assert sha(data)==r["before"],n
 p.write_bytes(data)
for flags in (["--check"],[]):
 subprocess.run(["git","-c","core.autocrlf=false","apply","--no-index","--directory=build-editor/src","--whitespace=nowarn",*flags,"-"],input=raw,check=True)
for r in records:
 assert sha((root/r["path"]).read_bytes())==r["after"],r["path"]
print(f"Verified {len(records)} gameplay changes over exact public WMP-1.7.27")
