"""Verify the exact scanned packages and delta before updating either channel."""
from pathlib import Path
import hashlib,json,os,zipfile
def sha(data): return hashlib.sha256(data).hexdigest()
def read(file): return json.loads(Path(file).read_text(encoding="utf-8-sig"))
def files(path):
    with zipfile.ZipFile(path) as z:
        names=[i.filename for i in z.infolist() if not i.is_dir()]
        assert len(names)==len(set(n.lower() for n in names))
        assert not any(n.startswith('/') or ':' in n or chr(92) in n or '..' in n.split('/') for n in names)
        assert not z.testzip()
        return {name:sha(z.read(name)) for name in names}
game=read('game/channel/update.json')
old=read('game/previous.json')

app=read('game/previous-launcher.json')
assert app['version']=='0.19' and app['sha256']==os.environ['APP_SHA']
assert old['full_sha256']=='a94c1c63f5249d8c4190e742c3f35c90a6a3cf24756ae0bd3b6253e463683f85'
assert old['channel']==game['channel']=='PUBLICZNY'
assert old['version']==game['delta_from']=='WMP-1.6.3' and game['version']=='WMP-1.6.4'
prefix='https://github.com/sokkipl/OpenTzar-Slowianie/releases/download/'
name='OpenTzar_WMP_1_6_4_Windows_x64.zip'
path=Path('game')/name
assert game['full_url']==prefix+'wmp-public-1-6-4/'+name
assert game['full_sha256']==sha(path.read_bytes())==os.environ['GAME_SHA']==Path('game/DEFENDER-APPROVED-GAME.txt').read_text().strip().lower()
assert game['files']==files(path)
assert old['files'].keys()==game['files'].keys()
assert {n for n,h in old['files'].items() if game['files'][n]!=h}=={'OpenTzar.exe'}
delta=Path('game/channel')/game['delta_url'].split('/')[-1]
assert game['delta_url']==prefix+'launcher-public-channel/'+delta.name
assert game['delta_sha256']==sha(delta.read_bytes())
changes=files(delta)
assert set(changes)=={'OpenTzar.exe'} and {**old['files'],**changes}==game['files']
assert game['mod_switches'] and {'libEGL.dll','libGLESv2.dll','OpenTzar.exe'}<=set(game['files'])
print('Verified',len(game['files']),'files and exe-only delta',delta.name,game['delta_sha256'])
