#!/usr/bin/env bash
set -euo pipefail
test "$GH_REPO" = sokkipl/OpenTzar-Slowianie
tag=launcher-v0.26
launcher=OpenTzar_Launcher_0.26.zip
self=launcher-self-channel
hash() { sha256sum "$1" | cut -d' ' -f1; }
test "$(hash previous-launcher.json)" = 8dbe3750c8c34c0289cf4e9e2acb447d7684479112664a69002f0b412ec250fe
test "$(jq -r .version previous-launcher.json)" = 0.25
test "$(jq -r .version launcher.json)" = 0.26
test "$(jq -r .sha256 launcher.json)" = "$(hash "$launcher")"
test "$(tr -d '[:space:]' < DEFENDER-APPROVED-LAUNCHER.txt)" = "$(hash "$launcher")"
test "$(jq -r .url launcher.json)" = "https://github.com/$GH_REPO/releases/download/$tag/$launcher"
python - <<'PY'
import json, hashlib, zipfile
from pathlib import Path
m=json.load(open("launcher.json"))
expected={"OpenTzarLauncher.exe","skin/play.png","skin/update.png","skin/settings.png","skin/about.png"}
assert set(m["files"])==expected
with zipfile.ZipFile("OpenTzar_Launcher_0.26.zip") as z:
    names=[i.filename for i in z.infolist() if not i.is_dir()]
    assert len(names)==len(expected) and set(names)==expected, names
    assert z.testzip() is None
    for name in names:
        assert hashlib.sha256(z.read(name)).hexdigest()==m["files"][name], name
print("Verified exact five launcher files and ZIP")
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
# No game release, public game manifest, test channel, or Discord changes.
gh release create "$tag" "$launcher" --target "$GITHUB_SHA" --draft --latest=false --title 'OpenTzar Launcher 0.26' --notes 'Dodano wyszarzony, nieaktywny przycisk MULTIPLAYER — WKRÓTCE. Rozgrywka sieciowa zostanie udostępniona po wdrożeniu serwera. Gra, mody, edytor, ustawienia i zapisy pozostają bez zmian.'
check_channel previous-launcher.json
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
echo "Published Launcher 0.26, self-update manifest verified, no Discord job"
echo "Launcher ZIP SHA256: $(hash "$launcher")"
