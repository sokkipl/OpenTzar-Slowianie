from pathlib import Path
import hashlib,subprocess,json
root=Path(__file__).resolve().parent.parent; here=root/'rc23'; sha=lambda d:hashlib.sha256(d).hexdigest()
p=root/'build-editor/src/src/menu.rs'; d=p.read_bytes().replace(b'\r\n',b'\n'); assert sha(d)=='5a923bf81dafc850094a7c804b1236a3b99799748790d3abcd7f3989aa8c0d58'
a=b'if key.is_empty() { "Wyniki".into() } else { locale.label("singlescr", key) }';b=b'if key.is_empty() { "WYNIKI".into() } else { locale.label("singlescr", key) }';assert d.count(a)==1;d=d.replace(a,b);assert sha(d)=='e098183ad0c0c98bbd17202a4746950817ddf4811e3dcbe7be265f68468562e5';p.write_bytes(d)
print('RC2.3: WYNIKI uses same original centered button geometry')
manifest=json.loads((here/'hud-refine.json').read_text(encoding='utf-8'))
for m in manifest:
    p=root/'build-editor/src'/m['path'];data=p.read_bytes().replace(b'\r\n',b'\n');assert sha(data)==m['before'],m['path'];p.write_bytes(data)
subprocess.run(['git','-c','core.autocrlf=false','apply','--no-index','--directory=build-editor/src','--whitespace=nowarn','-'],input=(here/'hud-refine.patch').read_bytes().replace(b'\r\n',b'\n'),cwd=root,check=True)
for m in manifest:
    p=root/'build-editor/src'/m['path'];assert sha(p.read_bytes().replace(b'\r\n',b'\n'))==m['after'],m['path']
print('RC2.3: 116px aligned summary, 24px icons and original widened resource wells verified')
for path,before,after in [
 ('portal.js','607770858a775eec24da4ebb21a698ac903b83e863ceb65ae8dbdddba88f220d','58fe7391755a236aef0b5c259cbf3556ef69aa7d5a7e3275d8f46fa0db383bc6'),
 ('v6.js','e097c21901dbbef4637f6ffaca81cd04b35f666a2026513686c7fa4451957496','43b4994c0e4d30796f6ea8e833a902c4a1503678920c20bc0e580048e4142bd2')]:
    p=root/'package/ui'/path;d=(here/path).read_bytes().replace(b'\r\n',b'\n');assert sha(p.read_bytes().replace(b'\r\n',b'\n'))==before,path;assert sha(d)==after,path;p.write_bytes(d)
print('RC2.3: original RGB555 player colour bar slots verified')
