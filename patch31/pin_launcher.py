from pathlib import Path
import json,re
m=json.loads(Path('Candidate.payload.json').read_text(encoding='utf-8-sig'))
assert re.fullmatch('[a-f0-9]{64}',m['payloadId'])
assert len(m['files'])==1292 and all(k in m['files'] for k in ('Game/OpenTzar.exe','OpenTzar-FINAL-RC2.exe','opentzar_direct_transport.dll'))
s=Path('patch31/Launcher31.cs').read_text(encoding='utf-8-sig')
for a,b in [('a'*64,m['payloadId']),('b'*64,m['files']['Game/OpenTzar.exe']),('m.files.Count!=3','m.files.Count!='+str(len(m['files'])))]:
 assert s.count(a)==1,(a,s.count(a));s=s.replace(a,b)
Path('Launcher31.cs').write_text(s,encoding='utf-8-sig')
Path('beta.json').write_text(json.dumps(m),encoding='utf-8')
