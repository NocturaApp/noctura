#!/usr/bin/env bash
# Pune fișierele date în release-ul tag-ului curent, din build.yml, la sfârșitul
# fiecărui sistem (Windows, Linux, macOS). Așa fiecare sistem apare în release
# imediat ce îi e gata build-ul, fără să-l aștepte pe cel mai lent: un Mac care
# stă la coadă la GitHub nu mai ține pe loc actualizarea de pe Windows și Linux.
# Aplicația anunță versiunea nouă doar când are pachetul ei (`update_check.rs`).
#
# Folosire:  scripts/publish_release.sh fișier...   (cu GH_TOKEN și GITHUB_REF_NAME)
set -euo pipefail

tag="$GITHUB_REF_NAME"

# Primul sistem gata face release-ul. Dacă două îl fac deodată, unul primește
# eroare că există deja; e în regulă, de aceea verificăm abia la încărcare.
if ! gh release view "$tag" >/dev/null 2>&1; then
    gh release create "$tag" --generate-notes --title "$tag" || true
fi

# --clobber: la o repornire a build-ului, fișierul vechi e înlocuit, nu dublat.
gh release upload "$tag" "$@" --clobber
