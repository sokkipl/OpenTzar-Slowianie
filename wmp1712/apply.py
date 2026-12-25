from pathlib import Path
import tempfile, hashlib, subprocess
root=Path('build-editor/src')
files={"src/gameplay/movement.rs": ["6991772d51903a9d687ae4f5e3692901841ad6636e3ca762380aa0fd155662ad", "166ddedb47e972962a94e563f7a920abe71e48492fb0a68767653f3d0276336c"], "src/gameplay/pathing.rs": ["8691a88880f0343453ce95f9e8c876a285011f0b99e8c6bfa12b69b0af0b8ff9", "280a73ac537c93fa28445c9f335cda67726c31dcbcf3c04ba75cb83338559a89"]}
patch=Path('wmp1712/campaign.patch').read_bytes().replace(b'\r\n',b'\n')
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
print('WMP-1.7.12 verified against 1.7.11')
