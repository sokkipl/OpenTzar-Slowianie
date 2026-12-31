#!/usr/bin/env bash
set -euo pipefail
tag=wmp-public-1-7-27
game=OpenTzar_WMP_1_7_27_Windows_x64.zip
channel=launcher-public-channel
test "$(tr -d '[:space:]' < DEFENDER-APPROVED-GAME.txt)" = "$(sha256sum "$game" |cut -d' ' -f1)"
test "$(jq -r .version previous.json)" = WMP-1.7.26
test "$(jq -r .version channel/update.json)" = WMP-1.7.27
test "$(jq -r .full_sha256 channel/update.json)" = "$(sha256sum "$game"|cut -d' ' -f1)"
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
}
check_old
gh release create "$tag" "$game" Cargo.lock --target "$GITHUB_SHA" --draft --latest=false --title 'OpenTzar WMP-1.7.27 – Poprawki edytora map i kampanii' --notes "$(jq -r .notes channel/update.json)"
if jq -e '.delta_url' channel/update.json >/dev/null; then
  delta="channel/$(basename "$(jq -r .delta_url channel/update.json)")"
  test "$(jq -r .delta_sha256 channel/update.json)" = "$(sha256sum "$delta"|cut -d' ' -f1)"
  gh release upload "$channel" "$delta"
  verify "$channel" "$delta"
fi
check_old
gh release edit "$tag" --draft=false --latest=false
verify "$tag" "$game"
check_old
mkdir -p rollback
cp previous.json rollback/update.json
restore() {
  if check_channel "$1" "$2" "$3" || ! gh release view "$1" --json assets --jq '.assets[].name' | grep -Fxq "$2"; then
    gh release upload "$1" "rollback/$2" --clobber
  fi
}
if ! gh release upload "$channel" channel/update.json --clobber || ! check_channel "$channel" update.json channel/update.json; then
  restore "$channel" update.json channel/update.json
  exit 1
fi
echo "Published WMP-1.7.27, game channel verified"


echo "digest=$(sha256sum "$game"|cut -d' ' -f1)" >> "$GITHUB_OUTPUT"
