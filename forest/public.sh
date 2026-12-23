#!/usr/bin/env bash
set -euo pipefail
tag=wmp-public-1-7-10
game=OpenTzar_WMP_1_7_10_Windows_x64.zip
channel=launcher-public-channel
test "$(tr -d '[:space:]' < DEFENDER-APPROVED-GAME.txt)" = "$(sha256sum "$game"|cut -d' ' -f1)"
test "$(jq -r .version previous.json)" = WMP-1.7.9
test "$(jq -r .full_sha256 previous.json)" = cae3e059cf49632d34d9406dc919dfc18fa26ecb09103fdae59de5c72365ec07
test "$(jq -r .version channel/update.json)" = WMP-1.7.10
test "$(jq -r .full_sha256 channel/update.json)" = "$(sha256sum "$game"|cut -d' ' -f1)"
check_channel() {
  gh release download "$1" -p "$2" -O live.json --clobber && cmp live.json "$3"
}
verify() {
  local sum
  sum=$(gh api "repos/$GH_REPO/releases/tags/$1" --jq ".assets[] | select(.name==\"$(basename "$2")\") | .digest")
  test "$sum" = "sha256:$(sha256sum "$2" |cut -d' ' -f1)"
}
check_channel "$channel" update.json previous.json
gh release create "$tag" "$game" Cargo.lock --target "$GITHUB_SHA" --draft --latest=false --title 'OpenTzar WMP-1.7.10 – Święty Las i Korzenie Leszego' --notes "$(jq -r .notes channel/update.json)"
if jq -e '.delta_url' channel/update.json >/dev/null; then
  delta="channel/$(basename "$(jq -r .delta_url channel/update.json)")"
  test "$(jq -r .delta_sha256 channel/update.json)" = "$(sha256sum "$delta"|cut -d' ' -f1)"
  gh release upload "$channel" "$delta"
  verify "$channel" "$delta"
fi
check_channel "$channel" update.json previous.json
gh release edit "$tag" --draft=false --latest=false
verify "$tag" "$game"
check_channel "$channel" update.json previous.json
mkdir -p rollback
cp previous.json rollback/update.json
if ! gh release upload "$channel" channel/update.json --clobber || ! check_channel "$channel" update.json channel/update.json; then
  if check_channel "$channel" update.json channel/update.json || ! gh release view "$channel" --json assets --jq '.assets[].name' | grep -Fxq update.json; then
    gh release upload "$channel" rollback/update.json --clobber
  fi
  exit 1
fi
echo 'Verified live launcher channel WMP-1.7.10'
gh api "repos/$GH_REPO/releases/tags/$tag" --jq '[.id,.html_url,.assets[].digest]'
