from pathlib import Path
import tempfile, hashlib, subprocess
root=Path('build-editor/src')
files={"src/gameplay/scripting.rs": ["6d8e0c67a16efe6681a33a491dc14ee38ddfe5993f53b616ce78384e7d9a151a", "26bb0ad7f2fa9cf7ed6a67174ebdaee30ead3d5afe89a2eb108959553623e608"], "src/world/editor_catalog/triggers.rs": ["07b764a22d3a424e7954aa37af5fbb10809ab3752778a2acc9ebc45065910519", "b7ed83775cbfcc58f75f8934ffebfe43d96770ab5f276a524280e2e36f31b08e"], "src/world/editor_catalog/workspace.rs": ["4c8715ea13dfbab83a07b26746ca4da9f9b1d1a3828fa17b249f5326f11b94e8", "0d88d9e375888f90a3f26231220ba818fd7cc03c658d3b600546765b826d0d31"]}
patch=Path('wmp1711/editor.patch').read_bytes().replace(b'\r\n',b'\n')
def sha(data): return hashlib.sha256(data).hexdigest()
with tempfile.TemporaryDirectory() as work:
    for name,(before,after) in files.items():
        dest=Path(work)/name
        dest.parent.mkdir(parents=True,exist_ok=True)
        data=(root/name).read_bytes().replace(b'\r\n',b'\n')
        assert sha(data)==before,(name,sha(data),before)
        dest.write_bytes(data)
    subprocess.run(['git','-c','core.autocrlf=false','apply','--whitespace=error','-'],cwd=work,input=patch,check=True)
    for name,(before,after) in files.items():
        data=(Path(work)/name).read_bytes()
        assert sha(data)==after,name
        (root/name).write_bytes(data)
print('WMP-1.7.11 verified against 1.7.10')
