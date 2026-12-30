from pathlib import Path
import io,hashlib,json,zipfile
here=Path(__file__).resolve().parent
root=Path('build-editor/src').resolve()
sha=lambda x:hashlib.sha256(x).hexdigest()
manifest=json.loads((here/'manifest.json').read_text())
assert manifest['base']=='WMP-1.7.25'
blob=b''.join(p.read_bytes() for p in sorted(here.glob('source.zip.[0-9][0-9]')))
assert sha(blob)==(here/'source.sha256').read_text().strip()
with zipfile.ZipFile(io.BytesIO(blob)) as z:
    assert len(z.namelist())==len(set(z.namelist())) and set(z.namelist())==set(manifest['files'])
    data={}
    for name,v in manifest['files'].items():
        target=root/name
        assert target.resolve().is_relative_to(root) and target.suffix=='.rs'
        assert (not target.exists() if v['before'] is None else target.is_file() and sha(target.read_bytes())==v['before']),f'Wrong base: {name}'
        data[name]=z.read(name)
        assert sha(data[name])==v['after'],f'Damaged overlay: {name}'
    for name,body in data.items():
        target=root/name;target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(body)
print('AI TEST06 UI V2 applied over exact WMP-1.7.25 base.')
