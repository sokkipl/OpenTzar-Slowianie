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

for diff in ['enrollment_client.diff','rank_ui.diff']:
    subprocess.run(['git','apply','--check',str(root/'rc2'/diff)],cwd=root,check=True)
    subprocess.run(['git','apply',str(root/'rc2'/diff)],cwd=root,check=True)
print('Open enrollment capability and accurate profile ranking UI applied')
