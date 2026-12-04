#!/usr/bin/env bash
# Pune fișierele date într-un release, din build.yml, la sfârșitul fiecărui sistem
# (Windows, Linux, macOS). Așa fiecare sistem apare în release imediat ce îi e gata
# build-ul, fără să-l aștepte pe cel mai lent. Aplicația anunță versiunea nouă
# doar când are pachetul ei (`update_check.rs`).
#
# Două canale (`update_channel.rs`):
# - un tag ca v0.1.25 face o versiune stabilă, cu release-ul acelui tag;
# - un push pe main face o versiune de test, un pre-release v0.1.24.57, unde 57
#   e numărul build-ului (NOCTURA_BUILD, pus de build.yml și în aplicație).
#   Păstrăm doar ultimele câteva, ca lista de release-uri să nu crească la nesfârșit.
#
# Folosire:  scripts/publish_release.sh fișier...
# (cu GH_TOKEN, GITHUB_REF, GITHUB_REF_NAME, GITHUB_SHA și NOCTURA_BUILD)
set -euo pipefail

KEEP_DEV=5

stable=false
if [[ "$GITHUB_REF" == refs/tags/* ]]; then
    stable=true
fi

if [[ "$stable" == true ]]; then
    tag="$GITHUB_REF_NAME"
else
    version=$(grep -m1 '^version' crates/app/Cargo.toml | cut -d'"' -f2)
    tag="v$version.$NOCTURA_BUILD"
fi

# Primul sistem gata face release-ul. Dacă două îl fac deodată, unul primește
# eroare că există deja; e în regulă, de aceea verificăm abia la încărcare.
if ! gh release view "$tag" >/dev/null 2>&1; then
    if [[ "$stable" == true ]]; then
        gh release create "$tag" --generate-notes --title "$tag" || true
    else
        gh release create "$tag" --prerelease --target "$GITHUB_SHA" \
            --generate-notes --title "$tag" || true
    fi
fi

# --clobber: la o repornire a build-ului, fișierul vechi e înlocuit, nu dublat.
gh release upload "$tag" "$@" --clobber

# Versiunile de test mai vechi de ultimele KEEP_DEV pleacă, cu tag cu tot.
# Lista vine de la cea mai nouă la cea mai veche.
if [[ "$stable" == false ]]; then
    gh release list --limit 100 --json tagName,isPrerelease \
        --jq "[.[] | select(.isPrerelease)] | .[$KEEP_DEV:] | .[].tagName" |
        while read -r old; do
            gh release delete "$old" --cleanup-tag --yes || true
        done
fi
