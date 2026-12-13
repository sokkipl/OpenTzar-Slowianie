#!/usr/bin/env bash
# Run only after Windows tests, local simulation parity and hash checks.
set -euo pipefail
tag=wmp-public-1-6-3
game=OpenTzar_WMP_1_6_3_Windows_x64.zip
channel=launcher-public-channel
test "$GAME_SHA" = "$(sha256sum "$game"|cut -d' ' -f1)"
test "$(jq -r .version previous.json)" = WMP-1.6.2
test "$(jq -r .version channel/update.json)" = WMP-1.6.3
test "$(jq -r .full_sha256 channel/update.json)" = "$GAME_SHA"
check_channel() {
  gh release download "$channel" -p update.json -O live.json --clobber && cmp live.json "$1"
}
check_launcher() {
  gh release download launcher-self-channel -p launcher.json -O current-launcher.json --clobber && cmp current-launcher.json previous-launcher.json
}
verify() {
  local sum
  sum=$(gh api "repos/$GH_REPO/releases/tags/$1" --jq ".assets[] | select(.name==\"$(basename "$2")\") | .digest")
  test "$sum" = "sha256:$(sha256sum "$2" |cut -d' ' -f1)"
}
check_channel previous.json
check_launcher
gh release create "$tag" "$game" Cargo.lock --target "$GAME_SOURCE" --draft --latest=false --title 'OpenTzar WMP-1.6.3 – wydajność Turbo na dużych mapach' --notes "$(jq -r .notes channel/update.json) Powrót przez Ustawienia → Przywróć poprzednią wersję. Źródła i procedura budowy https://github.com/$GH_REPO/tree/$GAME_SOURCE oraz .github/workflows/turbo163.yml. ANGLE https://github.com/EdgeFirstAI/angle-package/releases/tag/v2.1.28252"
delta="channel/$(basename "$(jq -r .delta_url channel/update.json)")"
test "$(jq -r .delta_sha256 channel/update.json)" = "$(sha256sum "$delta"|cut -d' ' -f1)"
if ! verify "$channel" "$delta"; then gh release upload "$channel" "$delta"; fi
verify "$channel" "$delta"
check_channel previous.json
check_launcher
gh release edit "$tag" --draft=false --latest=false
verify "$tag" "$game"
verify "$tag" Cargo.lock
mkdir -p rollback
cp previous.json rollback/update.json
check_channel previous.json
if ! gh release upload "$channel" channel/update.json --clobber || ! check_channel channel/update.json; then
  if check_channel channel/update.json; then
    gh release upload "$channel" rollback/update.json --clobber
  elif ! gh release view "$channel" --json assets --jq '.assets[].name' | grep -Fxq update.json; then
    gh release upload "$channel" rollback/update.json
  fi
  exit 1
fi
echo "Verified public manifest WMP-1.6.3"
