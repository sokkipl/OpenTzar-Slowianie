from pathlib import Path
import io,hashlib,zipfile,sys,json
root=Path(sys.argv[1])
here=Path(__file__).parent
for part,sha in [('art','682aa7cfda93ae18909416f880dd09e09ad5e181f612b6dbd04e885b450cc07e'),('src','7b5b5d672410c846518c75fe6b29810a1d50f772f0f9d1ec54771544d511ee7d')]:
 data=b''.join(p.read_bytes() for p in sorted(here.glob(part+'.z[0-9][0-9]')))
 assert hashlib.sha256(data).hexdigest()==sha
 with zipfile.ZipFile(io.BytesIO(data)) as z:
  assert not z.testzip()
  for k in z.namelist():
   assert not any(v in k for v in ('..',':','\\')) and not k.startswith('/')
   assert k.startswith(('art/','src/','languages/')) or k in ('Cargo.toml','Cargo.lock','build.rs')
  z.extractall(root)
for name,expected in json.loads((here/'assets.json').read_text()).items():
 assert hashlib.sha256((root/name).read_bytes()).hexdigest()==expected,name
print('Slavs 1.0 sources and artwork validated')
(root/'src/frontend/regression_tests.rs').write_bytes((here/'regression_tests.rs').read_bytes())
for path in ('src/hud.rs','src/gameplay/production_tests.rs'):
 (root/path).write_bytes((here/Path(path).name).read_bytes())
