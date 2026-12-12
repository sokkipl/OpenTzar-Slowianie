#!/usr/bin/env bash
set -euo pipefail
app=app/OpenTzar_Launcher_0.19.zip
game=game/OpenTzar_WMP_1_6_1_Windows_x64.zip
delta=$(find game/channel -name 'delta-*.zip' -type f)
game_tag=wmp-public-1-6-1
app_tag=launcher-v0.19
compare_channel() {
    local tag=$1 expected=$2 name
    name=$(basename "$expected")
    gh release download "$tag" -p "$name" -O check.json --clobber || return 1
    cmp "$expected" check.json
}
mkdir -p previous
cp app/old-manifest.json previous/launcher.json
cp game/previous.json previous/update.json
check_previous() {
    compare_channel launcher-public-channel previous/update.json
    compare_channel launcher-self-channel previous/launcher.json
}
asset_digest() {
    local tag=$1 file=$2 name digest
    name=$(basename "$file")
    digest=$(gh api "repos/$GH_REPO/releases/tags/$tag" --jq ".assets[] | select(.name==\"$name\") | .digest")
    test "$digest" = "sha256:$(sha256sum "$file" | cut -d' ' -f1)"
}
check_previous
if ! gh release view "$game_tag" >/dev/null 2>&1; then
    gh release create "$game_tag" "$game" game/Cargo.lock --target "$GAME_SOURCE" --latest=false --title 'OpenTzar WMP-1.6.1 – Turbo i starsze karty graficzne' --notes "Windows x64. Optymalizacja widoczności na w pełni odkrytych mapach bez mgły, minimapy i pamięci siatki ruchu. Alternatywny panel HUD z lokalnego Tzara przy brakującym lub niewymiarowym SCREEN 1024. Tryb Legacy przez ANGLE dla zgodnych kart Direct3D 11. Bez zmiany tempa gry, formatu map i zapisów. Wymaga oryginalnej instalacji Tzara. Testy automatyczne i syntetyczne, bez pomiaru FPS na komputerze gracza. Zaktualizuj też launcher do 0.19. Powrót przez Ustawienia → Przywróć poprzednią wersję. Źródła i procedura budowy https://github.com/$GH_REPO/tree/$GAME_SOURCE oraz .github/workflows/turbo-gpu.yml. ANGLE https://github.com/EdgeFirstAI/angle-package/releases/tag/v2.1.28252"
fi
asset_digest "$game_tag" "$game"
asset_digest "$game_tag" game/Cargo.lock
if ! gh release view "$app_tag" >/dev/null 2>&1; then
    gh release create "$app_tag" "$app" --target "$APP_SOURCE" --latest=false --title 'OpenTzar Launcher 0.19 – wybór grafiki' --notes "W Ustawieniach klikaj przycisk Grafika, aby wybrać Auto, Vulkan lub Legacy (starsze karty), a następnie Zapisz. Tryb Legacy wymaga aktualizacji gry do WMP-1.6.1 i zgodnego sterownika Direct3D 11. Auto najpierw sprawdza dostępność Vulkan. Przełącznik działa dla gry i edytora. Launcher wykrywa też błędy tuż po starcie gry. Źródła https://github.com/$GH_REPO/tree/$APP_SOURCE"
fi
asset_digest "$app_tag" "$app"
if ! asset_digest launcher-public-channel "$delta"; then gh release upload launcher-public-channel "$delta"; fi
asset_digest launcher-public-channel "$delta"
check_previous
# Keep the old manifests available if either upload or verification fails.
rollback_one() {
    local tag=$1 oldfile=$2 newfile=$3
    if compare_channel "$tag" "$newfile"; then
        gh release upload "$tag" "$oldfile" --clobber
    elif ! gh release view "$tag" --json assets --jq '.assets[].name' | grep -Fxq "$(basename "$oldfile")"; then
        gh release upload "$tag" "$oldfile"
    fi
}
rollback() {
    trap - ERR
    set +e
    rollback_one launcher-self-channel previous/launcher.json app/launcher.json
    rollback_one launcher-public-channel previous/update.json game/channel/update.json
    exit 1
}
trap rollback ERR
gh release upload launcher-public-channel game/channel/update.json --clobber
compare_channel launcher-public-channel game/channel/update.json
compare_channel launcher-self-channel previous/launcher.json
gh release upload launcher-self-channel app/launcher.json --clobber
compare_channel launcher-public-channel game/channel/update.json
compare_channel launcher-self-channel app/launcher.json
trap - ERR
echo "Both public channel manifests verified."
