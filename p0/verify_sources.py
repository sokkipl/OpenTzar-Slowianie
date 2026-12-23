from pathlib import Path
import hashlib,json
root=Path('build-editor/src')
for n,h in json.loads(Path('p0/source-hashes.json').read_text()).items():
    p=root/n
    assert p.is_file() and hashlib.sha256(p.read_bytes()).hexdigest()==h,n
assert hashlib.sha256((root/'Cargo.lock').read_bytes()).hexdigest()=='0a8445bddb0420fb3ca57e5741882761cd786aa9acc129c4e115cc6ecc39ed5c'
print('All source patch files match Astra candidate, lockfile verified')
