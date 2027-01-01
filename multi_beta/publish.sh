#!/usr/bin/env bash
set -euo pipefail
test "$GH_REPO" = sokkipl/OpenTzar-Slowianie
tag=launcher-v0.27
beta_tag=multi-beta-public-channel
launcher=OpenTzar_Launcher_0.27.zip
beta=OpenTzar_MULTI_BETA_20270101_Windows_x64.zip
self=launcher-self-channel
hash() { sha256sum "$1" | cut -d' ' -f1; }
test "$(hash previous-launcher.json)" = caca3bac0808a03f270e1867c0da219b131ceb2462d87412ea0955ebd9208a0c
test "$(jq -r .version previous-launcher.json)" = 0.26
test "$(jq -r .version launcher.json)" = 0.27
test "$(jq -r .sha256 launcher.json)" = "$(hash "$launcher")"
test "$(jq -r .sha256 beta.json)" = "$(hash "$beta")"
test "$(tr -d '[:space:]' < DEFENDER-APPROVED-LAUNCHER.txt)" = "$(hash "$launcher")"
test "$(tr -d '[:space:]' < DEFENDER-APPROVED-BETA.txt)" = "$(hash "$beta")"
test "$(jq -r .url launcher.json)" = "https://github.com/$GH_REPO/releases/download/$tag/$launcher"
test "$(jq -r .url beta.json)" = "https://github.com/$GH_REPO/releases/download/$beta_tag/$beta"
python - <<'PY'
import json, hashlib, zipfile, pathlib, re
for file,mfile in [('OpenTzar_Launcher_0.27.zip','launcher.json'),('OpenTzar_MULTI_BETA_20270101_Windows_x64.zip','beta.json')]:
 m=json.load(open(mfile))
 with zipfile.ZipFile(file) as z:
  ns=[e.filename for e in z.infolist() if not e.is_dir()]
  assert set(ns)==set(m['files']) and len(ns)==len(set(n.lower() for n in ns)) and z.testzip() is None
  for n in ns:
   assert not pathlib.PurePosixPath(n).is_absolute() and not any(p in ('','..','.') for p in n.split('/')) and '\\' not in n and ':' not in n
   assert not re.search(r'(?i)\.(wdt|wdk|pem|key)$|(^|/)(accounts11\.json|smoke-accounts\.json|known_hosts|ready\.json)$',n)
   assert hashlib.sha256(z.read(n)).hexdigest()==m['files'][n],n
  if mfile=='launcher.json':assert set(ns)=={'OpenTzarLauncher.exe','skin/play.png','skin/update.png','skin/settings.png','skin/about.png'}
  else:
   game=json.loads(z.read('Game/.ot-launcher-manifest.json'))
   assert len(game['files'])==1279
   assert all(m['files']['Game/'+n]==h for n,h in game['files'].items())
print('Exact two Windows packages verified.')
PY
check_channel() {
  gh release download "$self" -p launcher.json -O live.json --clobber && cmp -s live.json "$1"
}
verify() {
  local sum
  sum=$(gh api "repos/$GH_REPO/releases/tags/$1" --jq ".assets[] | select(.name==\"$(basename "$2")\") | .digest")
  test "$sum" = "sha256:$(hash "$2")"
}
check_channel previous-launcher.json
# A channel tag is ignored by the existing Discord notifier, and the launcher
# title has the supported 'review' opt-out. Both are publicly downloadable
# only after the already accepted QA and hash gates.
gh release create "$beta_tag" "$beta" beta.json --target "$GITHUB_SHA" --draft --prerelease --latest=false --title 'OpenTzar Multiplayer – publiczna beta' --notes 'Testowy multiplayer internetowy. Pięć poprawek P1 zatwierdzonych w meczu i przywrócone natywne znaczniki rozkazów. Gra przez serwer z kontem testowym; rejestracja i ranking nie są otwarte. Wymaga oryginalnego Tzara.'
gh release create "$tag" "$launcher" --target "$GITHUB_SHA" --draft --latest=false --title 'OpenTzar Launcher 0.27 - publiczna beta - review' --notes 'Aktywny przycisk MULTIPLAYER – BETA automatycznie pobiera, weryfikuje i uruchamia odizolowanego klienta. Gra standardowa, edytor, mody i publiczne zapisy nie zmieniają się. Beta wymaga konta testowego.'
# Explicitly register both draft release IDs as opted out of Discord before
# either is published; preserve the notifier's existing state and retry on
# concurrent state writes. The title/channel filters also prevent race alerts.
gh api "repos/$GH_REPO/releases?per_page=100" --paginate --jq ".[] | select(.tag_name==\"$tag\" or .tag_name==\"$beta_tag\") | .id" > muted.txt
test "$(sort -u muted.txt | wc -l)" = 2
for i in 1 2 3 4 5; do
  gh api "repos/$GH_REPO/contents/discord-announced.json?ref=discord-notify-state" > notify-current.json
  python - <<'PY'
import base64,json
r=json.load(open('notify-current.json'))
ids=set(json.loads(base64.b64decode(r['content']))['release_ids'])
ids.update(int(i) for i in open('muted.txt'))
out={'message':'Skip Discord notification for requested public beta and launcher 0.27','branch':'discord-notify-state','sha':r['sha'],'content':base64.b64encode(json.dumps({'release_ids':sorted(ids)},indent=2).encode()).decode()}
json.dump(out,open('notify-update.json','w'))
PY
  if gh api -X PUT "repos/$GH_REPO/contents/discord-announced.json" --input notify-update.json >/dev/null; then break; fi
  sleep 2
done
gh api "repos/$GH_REPO/contents/discord-announced.json?ref=discord-notify-state" > notify-confirmed.json
python - <<'PY'
import base64,json
ids=set(json.loads(base64.b64decode(json.load(open('notify-confirmed.json'))['content']))['release_ids'])
assert all(int(i) in ids for i in open('muted.txt'))
PY
check_channel previous-launcher.json
gh release edit "$beta_tag" --draft=false --latest=false
verify "$beta_tag" "$beta"
verify "$beta_tag" beta.json
gh release edit "$tag" --draft=false --latest=false
verify "$tag" "$launcher"
check_channel previous-launcher.json
mkdir -p rollback
cp previous-launcher.json rollback/launcher.json
restore() {
  if check_channel launcher.json || ! gh release view "$self" --json assets --jq '.assets[].name' | grep -Fxq launcher.json; then
    gh release upload "$self" rollback/launcher.json --clobber
    check_channel previous-launcher.json
  fi
}
if ! gh release upload "$self" launcher.json --clobber || ! check_channel launcher.json || ! verify "$self" launcher.json; then
  restore
  exit 1
fi
echo "Public multiplayer beta, launcher 0.27 and verified self-channel published without Discord notification."
echo "Stable game channel unchanged."
