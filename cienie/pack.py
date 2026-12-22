"""Asset-only update. No replacement of any executable or unit data."""
from pathlib import Path
import io,hashlib,tarfile,zipfile,json,struct
root=Path(__file__).parent
sha=lambda b:hashlib.sha256(b).hexdigest()
prior=json.loads(Path('previous.json').read_text(encoding="utf-8-sig"))
assert prior["channel"]=="PUBLICZNY" and prior["version"]=="WMP-1.7.7"
assert sha(Path("previous.zip").read_bytes())==prior["full_sha256"]=="b3742357c6d739077f5a60509fe9a733b495e5014c07d75fe3918773cff570e0"
blob=b''.join(f.read_bytes() for f in sorted(root.glob('shadow.xz.??')))
assert sha(blob)==(root/'shadow.sha256').read_text().strip()
def validate(b):
 assert b[:4]==b' elr' and b[16:20]==b'RLE\0'
 cols,rows=struct.unpack_from('<II',b,4)
 w,h,kind=struct.unpack_from('<HHH',b,20)
 assert cols==8 and w==144 and h==rows*8*144 and kind==7
 at=38+h*4
 for y in range(h):
  assert struct.unpack_from('<I',b,38+y*4)[0]==at-38
  x=0
  while x<w:
   skip,count=b[at:at+2]
   assert skip+count
   x+=skip+count
   at+=2
  assert x==w
 assert at==len(b)
 return rows*cols
repl={}
frames=0
with tarfile.open(fileobj=io.BytesIO(blob),mode='r:xz') as tar:
 for item in tar:
  if item.isdir():continue
  name=Path(item.name).name
  assert item.isfile() and name.startswith('mw_') and name.endswith('_s.rle') and item.size<3000000
  path='Mods/MagiczneWrota/art/'+name
  b=tar.extractfile(item).read()
  frames+=validate(b)
  assert path not in repl and path in prior['files'] and sha(b)!=prior['files'][path]
  repl[path]=b
assert len(repl)==245 and frames==29072
with zipfile.ZipFile('previous.zip') as z, zipfile.ZipFile('OpenTzar_WMP_1_7_8_Windows_x64.zip','w',zipfile.ZIP_DEFLATED) as out:
 entries=[i.filename for i in z.infolist() if not i.is_dir()]
 assert len(entries)==len(set(entries)) and set(entries)==set(prior['files'])
 for n in entries:
  data=z.read(n)
  assert sha(data)==prior['files'][n]
  if n in repl:assert data[:38]==repl[n][:38]
  out.writestr(n,repl.pop(n,data))
 assert not repl
print('All 245 shadow sheets validated, all 29072 frames checked. Unchanged engine.')
