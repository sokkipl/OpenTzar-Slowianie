#!/usr/bin/env bash
set -euo pipefail
tag=wmp-public-1-7-3
game=OpenTzar_WMP_1_7_3_Windows_x64.zip
channel=launcher-public-channel
test "$(tr -d '[:space:]' < DEFENDER-APPROVED-GAME.txt)" = "$(sha256sum "$game" |cut -d' ' -f1)"
test "$(jq -r .version previous.json)" = WMP-1.7.2
test "$(jq -r .version channel/update.json)" = WMP-1.7.3
test "$(jq -r .full_sha256 channel/update.json)" = "$(sha256sum "$game"|cut -d' ' -f1)"
check_channel() {
  gh release download "$channel" -p update.json -O live.json --clobber && cmp live.json "$1"
}
verify() {
  local sum
  sum=$(gh api "repos/$GH_REPO/releases/tags/$1" --jq ".assets[] | select(.name==\"$(basename "$2")\") | .digest")
  test "$sum" = "sha256:$(sha256sum "$2" |cut -d' ' -f1)"
}
check_channel previous.json
gh release download launcher-self-channel -p launcher.json -O live-launcher.json
cmp previous-launcher.json live-launcher.json
gh release create "$tag" "$game" Cargo.lock --target "$GITHUB_SHA" --draft --latest=false --title 'OpenTzar WMP-1.7.3 – Rekrutacja, badania, rozkazy i poprawki SI' --notes "$(jq -r .notes channel/update.json)"
if jq -e '.delta_url' channel/update.json >/dev/null; then
  delta="channel/$(basename "$(jq -r .delta_url channel/update.json)")"
  test "$(jq -r .delta_sha256 channel/update.json)" = "$(sha256sum "$delta"|cut -d' ' -f1)"
  gh release upload "$channel" "$delta"
  verify "$channel" "$delta"
fi
check_channel previous.json
gh release edit "$tag" --draft=false --latest=false
verify "$tag" "$game"
check_channel previous.json
mkdir -p rollback
cp previous.json rollback/update.json
if ! gh release upload "$channel" channel/update.json --clobber || ! check_channel channel/update.json; then
  if check_channel channel/update.json; then
    gh release upload "$channel" rollback/update.json --clobber
  elif ! gh release view "$channel" --json assets --jq '.assets[].name' | grep -Fxq update.json; then
    gh release upload "$channel" rollback/update.json
  fi
  exit 1
fi
release_id=$(gh api "repos/$GH_REPO/releases/tags/$tag" --jq .id)
echo "Published $tag, launcher verified, release ID $release_id"
gh workflow run discord-releases.yml --ref main -f mode=scan
for attempt in {1..36}; do
  if gh api "repos/$GH_REPO/contents/discord-announced.json?ref=discord-notify-state" --jq .content | base64 -d | jq -e --argjson id "$release_id" '.release_ids | index($id) != null' >/dev/null; then
    echo "Discord receipt confirmed for $tag ($release_id)"
    exit 0
  fi
  sleep 5
done
echo "Public release live, Discord receipt pending" >&2
exit 1
