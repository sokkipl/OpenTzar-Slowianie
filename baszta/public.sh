#!/usr/bin/env bash
set -euo pipefail
tag=wmp-public-1-7-16
game=OpenTzar_WMP_1_7_16_Windows_x64.zip
lt=launcher-v0.23
launcher=OpenTzar_Launcher_0.23.zip
channel=launcher-public-channel
self=launcher-self-channel
test "$(tr -d '[:space:]' < DEFENDER-APPROVED-GAME.txt)" = "$(sha256sum "$game" |cut -d' ' -f1)"
test "$(tr -d '[:space:]' < DEFENDER-APPROVED-LAUNCHER.txt)" = "$(sha256sum "$launcher"|cut -d' ' -f1)"
test "$(jq -r .version previous.json)" = WMP-1.7.15
test "$(jq -r .version previous-launcher.json)" = 0.22
test "$(jq -r .version channel/update.json)" = WMP-1.7.16
test "$(jq -r .version launcher.json)" = 0.23
test "$(jq -r .full_sha256 channel/update.json)" = "$(sha256sum "$game"|cut -d' ' -f1)"
test "$(jq -r .sha256 launcher.json)" = "$(sha256sum "$launcher"|cut -d' ' -f1)"
check_channel() {
  gh release download "$1" -p "$2" -O live.json --clobber && cmp live.json "$3"
}
verify() {
  local sum
  sum=$(gh api "repos/$GH_REPO/releases/tags/$1" --jq ".assets[] | select(.name==\"$(basename "$2")\") | .digest")
  test "$sum" = "sha256:$(sha256sum "$2" |cut -d' ' -f1)"
}
check_old() {
  check_channel "$channel" update.json previous.json
  check_channel "$self" launcher.json previous-launcher.json
}
check_old
gh release create "$tag" "$game" Cargo.lock --target "$GITHUB_SHA" --draft --latest=false --title 'OpenTzar WMP-1.7.16 – Ulepszona Baszta Artyleryjska' --notes "$(jq -r .notes channel/update.json)"
gh release create "$lt" "$launcher" --target "$GITHUB_SHA" --draft --latest=false --title 'OpenTzar Launcher 0.23 – Ulepszona Baszta Artyleryjska' --notes 'Mody → Następna → Ulepszona Baszta Artyleryjska. Wymaga gry WMP-1.7.16.'
if jq -e '.delta_url' channel/update.json >/dev/null; then
  delta="channel/$(basename "$(jq -r .delta_url channel/update.json)")"
  test "$(jq -r .delta_sha256 channel/update.json)" = "$(sha256sum "$delta"|cut -d' ' -f1)"
  gh release upload "$channel" "$delta"
  verify "$channel" "$delta"
fi
check_old
gh release edit "$tag" --draft=false --latest=false
verify "$tag" "$game"
gh release edit "$lt" --draft=false --latest=false
verify "$lt" "$launcher"
check_old
mkdir -p rollback
cp previous.json rollback/update.json
cp previous-launcher.json rollback/launcher.json
restore() {
  if check_channel "$1" "$2" "$3" || ! gh release view "$1" --json assets --jq '.assets[].name' | grep -Fxq "$2"; then
    gh release upload "$1" "rollback/$2" --clobber
  fi
}
if ! gh release upload "$channel" channel/update.json --clobber || ! check_channel "$channel" update.json channel/update.json ||
   ! gh release upload "$self" launcher.json --clobber || ! check_channel "$self" launcher.json launcher.json; then
  restore "$self" launcher.json launcher.json
  restore "$channel" update.json channel/update.json
  exit 1
fi
echo "Published WMP-1.7.16 and Launcher 0.23, both public channels verified"


echo "digest=$(sha256sum "$game"|cut -d' ' -f1)" >> "$GITHUB_OUTPUT"
echo "launcher=$(sha256sum "$launcher"|cut -d' ' -f1)" >> "$GITHUB_OUTPUT"
