from pathlib import Path
import hashlib,subprocess,json
root=Path(__file__).resolve().parent.parent
here=root/'rc22'
sha=lambda data:hashlib.sha256(data).hexdigest()
def patch(path,name,before,after):
    p=root/path
    data=p.read_bytes().replace(b'\r\n',b'\n')
    assert sha(data)==before,(path,sha(data))
    p.write_bytes(data)
    subprocess.run(['git','-c','core.autocrlf=false','apply','--no-index','--directory=build-editor/src','--whitespace=nowarn','-'],input=(here/name).read_bytes().replace(b'\r\n',b'\n'),cwd=root,check=True)
    assert sha(p.read_bytes().replace(b'\r\n',b'\n'))==after,(path,sha(p.read_bytes()))
def overlay(path,name,before,after):
    p=root/path; d=(here/name).read_bytes().replace(b'\r\n',b'\n')
    assert sha(p.read_bytes().replace(b'\r\n',b'\n'))==before,path
    assert sha(d)==after,name
    p.write_bytes(d)
patch('build-editor/src/src/menu.rs','menu.patch','4b4be868b14b1c65ecc906b618be62fc6bddfa8d13e7b4bd54efa452c9106410','5a923bf81dafc850094a7c804b1236a3b99799748790d3abcd7f3989aa8c0d58')
overlay('package/ui/portal.js','portal.js','85f3384c0b5cd08de898d4e63d9a406c2eed1bc69c5302539f42e07475a3703e','607770858a775eec24da4ebb21a698ac903b83e863ceb65ae8dbdddba88f220d')
overlay('package/ui/index.html','index.html','97504e0465847384d5e42956d580dcf58bba21a48a72f6c087085fbae673888b','f79b2c47d7f5bf077cb8c9ebd489eb440f332c8a62ddb16913d865801efe5571')
print('RC2.2: menu frames and portal overlays verified')

manifest=json.loads((here/'worker-grid.json').read_text(encoding='utf-8'))
for m in manifest:
    p=root/'build-editor/src'/m['path'];data=p.read_bytes().replace(b'\r\n',b'\n');assert sha(data)==m['before'],m['path'];p.write_bytes(data)
subprocess.run(['git','-c','core.autocrlf=false','apply','--no-index','--directory=build-editor/src','--whitespace=nowarn','-'],input=(here/'worker-grid.patch').read_bytes().replace(b'\r\n',b'\n'),cwd=root,check=True)
for m in manifest:
    p=root/'build-editor/src'/m['path'];assert sha(p.read_bytes().replace(b'\r\n',b'\n'))==m['after'],m['path']
print('RC2.2: 30px icons in two columns and map input protection verified')
