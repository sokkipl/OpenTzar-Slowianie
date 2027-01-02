#!/usr/bin/env bash
set -euo pipefail
[[ "$GH_REPO" == sokkipl/OpenTzar-Slowianie ]]
# Pins filled from final, individually reviewed QA artifacts only.
source ../rc23_release/pins.env
sha(){ sha256sum "$1" | cut -d' ' -f1; }
for pair in "${CLIENT_ID}:client.zip:${CLIENT_ARTIFACT_SHA}" "${LAUNCHER_ID}:launcher.zip:${LAUNCHER_ARTIFACT_SHA}"; do
  IFS=: read -r id name digest <<<"$pair"
  gh api "repos/$GH_REPO/actions/artifacts/$id/zip" > "$name"
  test "$(sha "$name")" = "$digest"
done
export MSI_SHA LAUNCHER_SHA PORTAL_SHA PAYLOAD_ID
python - <<'PY'
import json,zipfile,hashlib,io,pathlib,os
sha=lambda x:hashlib.sha256(x).hexdigest()
with zipfile.ZipFile('client.zip') as c,zipfile.ZipFile('launcher.zip') as l:
 assert c.testzip() is None and l.testzip() is None
 a=json.loads(c.read('Candidate.payload.json'));b=json.loads(c.read('client-review-files.json'));assert a['files']==b['files'] and a==json.loads(l.read('beta.json')) and a['payloadId']==os.environ['PAYLOAD_ID'] and len(a['files'])==1292
 assert a['files']['ui/v6.js']=='43b4994c0e4d30796f6ea8e833a902c4a1503678920c20bc0e580048e4142bd2' and a['files']['ui/portal.js']==os.environ['PORTAL_SHA'] and a['files']['ui/index.html']=='f79b2c47d7f5bf077cb8c9ebd489eb440f332c8a62ddb16913d865801efe5571'
 assert not any(pathlib.PurePosixPath(n).name.lower() in ('server.exe','verify13.exe') for n in a['files'])
 log=c.read('build-editor/src/rc2-engine-tests.log');assert b'480 passed; 0 failed' in log and b'test menu::tests::single_results_has_six_equal_original_frames ... ok' in log and b'test hud::multiplayer_worker_icons_are_larger_without_hud_overlap ... ok' in log
 msi=c.read('Candidate.msi');assert sha(msi)==os.environ['MSI_SHA'];pathlib.Path('OpenTzar_Multiplayer_Beta_0.29_Windows_x64.msi').write_bytes(msi)
 name='OpenTzar_Launcher_0.29.zip';z=l.read(name);assert sha(z)==os.environ['LAUNCHER_SHA'] and l.read('DEFENDER-APPROVED-LAUNCHER.txt').decode().strip()==sha(z)
 m=json.loads(l.read('launcher.json'));old=json.loads(l.read('previous-launcher.json'));assert m['version']=='0.29' and old['version']=='0.28' and m['sha256']==sha(z) and m['url']=='https://github.com/sokkipl/OpenTzar-Slowianie/releases/download/launcher-v0.29/'+name
 with zipfile.ZipFile(io.BytesIO(z)) as p:
  assert p.testzip() is None;assert {n:sha(p.read(n)) for n in p.namelist() if not n.endswith('/')}==m['files'];assert set(m['files'])=={'OpenTzarLauncher.exe','skin/play.png','skin/update.png','skin/settings.png','skin/about.png'}
 for n in (name,'launcher.json','previous-launcher.json'):pathlib.Path(n).write_bytes(l.read(n))
PY
check_channel(){ gh release download launcher-self-channel -p launcher.json -O live.json --clobber && cmp -s live.json "$1"; }
check_channel previous-launcher.json
m=OpenTzar_Multiplayer_Beta_0.29_Windows_x64.msi;l=OpenTzar_Launcher_0.29.zip
mt=multi-beta-v0.29-open;lt=launcher-v0.29
# Make both drafts before exposing either; never change stable game release or latest.
gh release create "$mt" "$m" --target "$CLIENT_COMMIT" --draft --prerelease --latest=false --title 'OpenTzar Multiplayer – otwarta beta 0.29' --notes-file ../rc23_release/multiplayer-release.md
gh release create "$lt" "$l" --target "$LAUNCHER_COMMIT" --draft --latest=false --title 'OpenTzar Launcher 0.29 – otwarta beta multiplayer' --notes-file ../rc23_release/launcher-release.md
for tag in "$mt" "$lt"; do gh release view "$tag" --json databaseId --jq .databaseId; done > muted.txt
# Prevent the generic release notifier sending twice or before channel verification.
for attempt in 1 2 3 4 5; do
 gh api "repos/$GH_REPO/contents/discord-announced.json?ref=discord-notify-state" > state.json
 python - <<'PY'
import json,base64
r=json.load(open('state.json'));d=json.loads(base64.b64decode(r['content']));ids={int(x) for x in open('muted.txt')};d['release_ids']=sorted(set(d['release_ids'])|ids)
json.dump({'message':'Reserve combined 0.29 multiplayer announcement after channel verified','branch':'discord-notify-state','sha':r['sha'],'content':base64.b64encode(json.dumps(d,indent=2).encode()).decode()},open('state-update.json','w'))
PY
 if gh api -X PUT "repos/$GH_REPO/contents/discord-announced.json" --input state-update.json >/dev/null; then break; fi; sleep 2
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
if ! gh release upload launcher-self-channel launcher.json --clobber || ! check_channel launcher.json; then
 if check_channel launcher.json || ! gh release view launcher-self-channel --json assets --jq '.assets[].name' | grep -Fxq launcher.json; then gh release upload launcher-self-channel rollback/launcher.json --clobber; check_channel previous-launcher.json; fi
 exit 1
fi
echo 'Public MSI and launcher exact; self-update 0.29 activated; WMP 1.7.28 unchanged.'
