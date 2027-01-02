from pathlib import Path,PurePosixPath
import zipfile,hashlib,json,subprocess
root=Path(__file__).resolve().parent.parent
zpath=root/'rc2/qa-source.zip'
sha=lambda b:hashlib.sha256(b).hexdigest()
assert sha(zpath.read_bytes())=='509a97d0dff1d3a2903426a325d9b0516e68f1f3203c0a51803282a1178dfed0'
engine=root/'build-editor/src'
with zipfile.ZipFile(zpath) as z:
    m=json.loads(z.read('engine/manifest.json'))
    assert m['base']=='b8665b73fc99a511d064649935ea2189f9aefd08'
    for name,h in m['files'].items():
        p=engine/name
        assert p.resolve().is_relative_to(engine.resolve()) and p.exists()
        base=p.read_bytes();data=z.read('engine/'+name)
        assert sha(base)==h['before'] or sha(base.replace(b'\r\n',b'\n'))==h['before'],name
        assert sha(data)==h['after'],name
    for name,h in m['files'].items(): (engine/name).write_bytes(z.read('engine/'+name))
    # Use the test-approved managed source, but preserve public preferences and labels.
    for name in ['Stone.cs','Portal.cs','PublicBeta.cs','Pair.cs','NativeDirect.cs']:
        data=z.read('launcher/'+name)
        if name=='Stone.cs':
            data=data.replace(b'ProfilesRC2Test',b'ProfilesRC1').replace(b'0.29 TEST',b'0.29')
        elif name=='PublicBeta.cs': data=data.replace(b'MultiPublicBetaRC2Test',b'MultiPublicBeta')
        (root/'package/src'/name).write_bytes(data)
    for name in ['portal.js','style.css','index.html','v6.js']:
        (root/'package/ui'/name).write_bytes(z.read('launcher/'+name))
# Preserve every existing MSI layout/security rule; require new exact executable name.
p=root/'msi-ref/multi_beta_msi/msi_author.py'
s=p.read_text(encoding='utf-8');a='if not fixture and "OpenTzar-FINAL-RC1.exe" not in files:'
assert s.count(a)==1
p.write_text(s.replace(a,'if not fixture and "OpenTzar-FINAL-RC2.exe" not in files:'),encoding='utf-8')
print('RC2 late source overlay applied:',len(m['files']),'engine files')

# Source files from the exact tested enrollment/rank UI overlay; normalize line endings only.
open_ui= [
  ("package/src/Portal.cs","open-Portal.cs","1517c543e503954f7dbdc8dd8432f626c9728da36c2ccfdff59bcb564119a465","13fe8ec8d32f2543ae67f1f6d31f6fd4c271639f43da01e79f9eb44f76ac3817"),
  ("package/ui/portal.js","open-portal.js","ec22f59ecfd42abbef3d8f9edcf86a592d45da37de97e3fe90308b2754e91255","1cc7b0315392dafcbf282f9a37448913bf8a428633f4680567cac3602eff2d72"),
]
for dest,name,before,after in open_ui:
    out=root/dest;data=(root/'rc2'/name).read_bytes().replace(b'\r\n',b'\n')
    assert sha(out.read_bytes().replace(b'\r\n',b'\n'))==before,dest
    assert sha(data)==after,name
    out.write_bytes(data)
print('Exact public enrollment UI installed')
