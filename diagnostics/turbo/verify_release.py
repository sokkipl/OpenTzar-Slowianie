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
app=read('app/launcher.json')
previous=read('app/old-manifest.json')
assert previous==read('game/previous-launcher.json')
assert old['full_sha256']=='72b162b0a22a6a27a913c17560042a21a739d2cb1276714e5190d0a513b2a1d7'
assert previous['sha256']=='c2ddb0ab25812e1e0a58db7cd7e527d57cda638afc7bab25a72dff9c57a2fa87'
assert old['channel']==game['channel']=='PUBLICZNY'
assert old['version']==game['delta_from']=='WMP-1.6' and game['version']=='WMP-1.6.1'
assert previous['version']=='0.18' and app['version']=='0.19'
prefix='https://github.com/sokkipl/OpenTzar-Slowianie/releases/download/'
for manifest,directory,key,tag,name,scan,digest in [
    (app,'app','','launcher-v0.19','OpenTzar_Launcher_0.19.zip','DEFENDER-APPROVED-SHA256.txt',os.environ['APP_SHA']),
    (game,'game','full_','wmp-public-1-6-1','OpenTzar_WMP_1_6_1_Windows_x64.zip','DEFENDER-APPROVED-GAME.txt',os.environ['GAME_SHA'])
]:
    path=Path(directory)/name
    assert manifest[key+'url']==prefix+tag+'/'+name
    assert manifest[key+'sha256']==sha(path.read_bytes())==digest==(path.parent/scan).read_text().strip().lower()
    assert manifest['files']==files(path)
    print(tag,digest)
assert set(previous['files'])==set(app['files'])
assert {n for n,h in previous['files'].items() if app['files'][n]!=h}=={'OpenTzarLauncher.exe'}
assert {n for n,h in old['files'].items() if game['files'][n]!=h}=={'OpenTzar.exe'}
delta=Path('game/channel')/game['delta_url'].split('/')[-1]
assert game['delta_url']==prefix+'launcher-public-channel/'+delta.name
assert game['delta_sha256']==sha(delta.read_bytes())
changes=files(delta)
assert set(changes)=={'OpenTzar.exe','libEGL.dll','libGLESv2.dll','ANGLE-LICENSE.txt','ANGLE-BUILD.txt'}
assert {**old['files'],**changes}==game['files']
print('Delta',delta.name,game['delta_sha256'])
game['notes']='Turbo na odkrytej mapie, minimapa, tryb Legacy dla starszych kart w launcherze 0.19 i obsługa nietypowych paneli 1024.'
Path('game/channel/update.json').write_bytes(json.dumps(game,ensure_ascii=False,indent=2).encode())
