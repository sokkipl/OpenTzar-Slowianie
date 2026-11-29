"""Apply a scoped B3 art patch to the verified public player package and build the full launcher download."""
import hashlib
import io
import json
from pathlib import Path
import re
import zipfile

def sha(data):
    return hashlib.sha256(data).hexdigest()

manifest = json.loads(Path('previous.json').read_text(encoding='utf-8-sig'))
if manifest['channel'] != 'PUBLICZNY' or manifest['version'] != 'TEST20.4-Edytor' or manifest['full_sha256'] != '8cc1db2189cf26b968ab89755256dc2f036771f33ee61aebf1208b0d66cffce6':
    raise SystemExit('Public game version changed; rebuild against current release.')
if sha(Path('base-player.zip').read_bytes()) != manifest['full_sha256']:
    raise SystemExit('Incorrect base package')
with zipfile.ZipFile('base-player.zip') as z:
    player = {f.filename:z.read(f) for f in z.infolist() if not f.is_dir()}
if {k:sha(v) for k,v in player.items()} != manifest['files']:
    raise SystemExit('Base contents differ from the public file manifest')
with zipfile.ZipFile('release-b3/B3_Studio.zip') as z:
    changes = {k[6:]:z.read(k) for k in z.namelist() if k.startswith('files/')}
army = 'tribal slinger shieldman rider lancer retainer heavyhorse javelin watcher'.split()
expected = {f'art/{folder}/{name}_{state}{suffix}.rle' for folder,names in [('army',army),('chram/motion',['mage','priest'])] for name in names for state in ['idle','walk','attack','die'] for suffix in ['','_s']}
expected |= {'art/chram/motion/leszy_attack.rle','src/army/motion.ini','src/chram/motion.ini'}
if set(changes) != expected:
    raise SystemExit('Unexpected patch scope')
for key, content in changes.items():
    name = 'src/'+key
    if name not in player:
        raise SystemExit('Missing base resource '+name)
    player[name]=content
root=Path('player-b3')
with zipfile.ZipFile('OpenTzar_TEST20_4_B3_Windows_x64.zip','w',zipfile.ZIP_DEFLATED,compresslevel=4) as z:
    for name,content in sorted(player.items()):
        target=root/name
        target.parent.mkdir(parents=True,exist_ok=True)
        target.write_bytes(content)
        z.writestr(name,content)
