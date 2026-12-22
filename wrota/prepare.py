from pathlib import Path
import hashlib,io,sys,tarfile,zipfile
here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/'slavs10'))
from prepare176 import verified,sources,tree_hash,editor_icons,inter_regular
root=Path('build-editor/src').resolve()
with zipfile.ZipFile(verified(Path('previous.zip'),'2d7542a1398096c89614b8ae6d57830582a881a72332788723a2a113d01993cf')) as z:
    exe=z.read('OpenTzar.exe')
sources(root)
if tree_hash(root)!='98c17353ec8abd7c71f231fd3325ecf25c018fde3897105f1ac8ca7979d58017':
    raise ValueError('Unexpected WMP-1.7.6 baseline')
assets=root/'src/frontend/editor'
(assets/'fluent-icons.rgba').write_bytes(editor_icons(exe))
(assets/'Inter-Regular.ttf').write_bytes(inter_regular(exe))
for key,dest in [('code',root),('art',Path('Mods')),('mod',Path('Mods'))]:
    blob=b''.join(p.read_bytes() for p in sorted(here.glob(key+'.xz.??')))
    if hashlib.sha256(blob).hexdigest()!=(here/(key+'.sha256')).read_text().strip():raise ValueError(key)
    with tarfile.open(fileobj=io.BytesIO(blob),mode='r:xz') as tar:
        for entry in tar:
            f=Path(entry.name)
            if entry.isdir():continue
            if (not entry.isfile() or not (dest/f).resolve().is_relative_to(dest.resolve()) or
                (key=='code' and not ((f.parts[0]=='src' and f.suffix=='.rs') or entry.name.startswith('tools/mw_'))) or
                (key!='code' and f.parts[0]!='MagiczneWrota')):raise ValueError(f)
            (dest/f).parent.mkdir(parents=True,exist_ok=True)
            (dest/f).write_bytes(tar.extractfile(entry).read())
assert len(list(Path('Mods').rglob('*.wav')))==288
assert len(list(Path('Mods/MagiczneWrota/rozkazy').glob('*.png')))==49
print('WMP-1.7.6 verified. Built sources for WMP-1.7.7')
