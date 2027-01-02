#!/usr/bin/env bash
set -euo pipefail
[[ "$GH_REPO" == sokkipl/OpenTzar-Slowianie ]]
source ../union30_release/pins.env
sha(){ sha256sum "$1" | cut -d' ' -f1; }
gh api "repos/$GH_REPO/actions/artifacts/$ARTIFACT_ID/zip" > verified.zip
test "$(sha verified.zip)" = "$ARTIFACT_SHA"
export MSI_SHA LAUNCHER_SHA PAYLOAD_ID
python - <<'PY'
import json,zipfile,hashlib,io,pathlib,os
sha=lambda b:hashlib.sha256(b).hexdigest()
z=zipfile.ZipFile('verified.zip');assert z.testzip() is None
a=json.loads(z.read('Candidate.payload.json'));base=json.loads(z.read('base-beta.json'));b=json.loads(z.read('client-review-files.json'));assert a==json.loads(z.read('beta.json')) and a['files']==b['files'] and a['payloadId']==os.environ['PAYLOAD_ID']
assert base['payloadId']=='d9c4b7f18f7241af11d986a2deda9cc96e25441eef69673f5a3f0407ee7bd6be' and set(a['files'])==set(base['files']) and len(a['files'])==1292 and [k for k in a['files'] if a['files'][k]!=base['files'][k]]==['OpenTzar-FINAL-RC2.exe']
assert a['files']['Game/OpenTzar.exe']=='67d1754269a6786d586d6f44335d6fc5717a186093d24ac2daa64a40625c945e'
assert a['files']['ui/portal.js']=='58fe7391755a236aef0b5c259cbf3556ef69aa7d5a7e3275d8f46fa0db383bc6' and a['files']['ui/v6.js']=='43b4994c0e4d30796f6ea8e833a902c4a1503678920c20bc0e580048e4142bd2'
assert not any(pathlib.PurePosixPath(n).name.lower() in ('server.exe','verify13.exe') for n in a['files'])
assert b'480 passed; 0 failed' in z.read('build-editor/src/rc2-engine-tests.log')
msi=z.read('Candidate.msi');assert sha(msi)==os.environ['MSI_SHA'];pathlib.Path('OpenTzar_Multiplayer_Beta_0.30_Windows_x64.msi').write_bytes(msi)
name='OpenTzar_Launcher_0.30.zip';data=z.read(name);assert sha(data)==os.environ['LAUNCHER_SHA']==z.read('DEFENDER-APPROVED-LAUNCHER.txt').decode().strip()
m=json.loads(z.read('launcher.json'));old=json.loads(z.read('previous-launcher.json'));assert m['version']=='0.30' and old['version']=='0.29' and old['sha256']=='59871c764445a25afa83fa06612376703cbe16913c20acc220039e91d9d974d9' and m['sha256']==sha(data)
assert m['url']=='https://github.com/sokkipl/OpenTzar-Slowianie/releases/download/launcher-v0.30/'+name
with zipfile.ZipFile(io.BytesIO(data)) as p:assert p.testzip() is None and {n:sha(p.read(n)) for n in p.namelist() if not n.endswith('/')}==m['files'] and set(m['files'])=={'OpenTzarLauncher.exe','skin/play.png','skin/update.png','skin/settings.png','skin/about.png'}
for n in (name,'launcher.json','previous-launcher.json'):pathlib.Path(n).write_bytes(z.read(n))
PY
check_channel(){ gh release download launcher-self-channel -p launcher.json -O live.json --clobber && cmp -s live.json "$1"; }
check_channel previous-launcher.json
m=OpenTzar_Multiplayer_Beta_0.30_Windows_x64.msi;l=OpenTzar_Launcher_0.30.zip;mt=multi-beta-v0.30-unified;lt=launcher-v0.30
gh release create "$mt" "$m" --target "$QA_COMMIT" --draft --prerelease --latest=false --title 'OpenTzar Multiplayer 0.30 – jedna nawigacja' --notes-file ../union30_release/multiplayer.md
gh release create "$lt" "$l" --target "$QA_COMMIT" --draft --latest=false --title 'OpenTzar Launcher 0.30 – jeden launcher' --notes-file ../union30_release/launcher.md
for tag in "$mt" "$lt";do gh release view "$tag" --json databaseId --jq .databaseId;done > muted.txt
# This follow-up has no separate Discord announcement request; the earlier 0.29 announcement remains.
for attempt in 1 2 3 4 5; do
 gh api "repos/$GH_REPO/contents/discord-announced.json?ref=discord-notify-state" > state.json
 python - <<'PY'
import json,base64
r=json.load(open('state.json'));d=json.loads(base64.b64decode(r['content']));ids={int(x) for x in open('muted.txt')};d['release_ids']=sorted(set(d['release_ids'])|ids)
json.dump({'message':'Suppress duplicate open beta release notification for launcher follow-up 0.30','branch':'discord-notify-state','sha':r['sha'],'content':base64.b64encode(json.dumps(d,indent=2).encode()).decode()},open('state-update.json','w'))
PY
 if gh api -X PUT "repos/$GH_REPO/contents/discord-announced.json" --input state-update.json >/dev/null;then break;fi;sleep 2
done
gh api "repos/$GH_REPO/contents/discord-announced.json?ref=discord-notify-state" > confirmed.json
python - <<'PY'
import json,base64
assert {int(x) for x in open('muted.txt')}<=set(json.loads(base64.b64decode(json.load(open('confirmed.json'))['content']))['release_ids'])
PY
check_channel previous-launcher.json
gh release edit "$mt" --draft=false --prerelease --latest=false
curl --fail --location --retry 3 "https://github.com/$GH_REPO/releases/download/$mt/$m" -o public.msi
test "$(sha public.msi)" = "$MSI_SHA"
gh release edit "$lt" --draft=false --latest=false
curl --fail --location --retry 3 "https://github.com/$GH_REPO/releases/download/$lt/$l" -o public.zip
test "$(sha public.zip)" = "$LAUNCHER_SHA"
check_channel previous-launcher.json
mkdir -p rollback;cp previous-launcher.json rollback/launcher.json
if ! gh release upload launcher-self-channel launcher.json --clobber || ! check_channel launcher.json;then
 if check_channel launcher.json || ! gh release view launcher-self-channel --json assets --jq '.assets[].name' | grep -Fxq launcher.json;then gh release upload launcher-self-channel rollback/launcher.json --clobber;check_channel previous-launcher.json;fi
 exit 1
fi
echo 'Unified 0.30 public channel verified. Exact RC2.3 engine, stable single WMP and server unchanged.'
