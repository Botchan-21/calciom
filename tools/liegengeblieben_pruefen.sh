#!/usr/bin/env bash
# Checks the repair of league matches left behind on a COPY of a real career (game.rs, vergangene_spiele::pruefweg_kopie):
#   tools/liegengeblieben_pruefen.sh <career.json> <new folder for the copy>
# The original is only read; its checksum is compared at the end. Sunderland careers are refused. Runs cargo test.
set -euo pipefail
[ $# -eq 2 ] || { sed -n '2,4p' "$0"; exit 2; }
quelle=$(realpath -- "$1"); ziel=$(realpath -m -- "$2")
name=$(basename -- "$quelle" .json)
info="${quelle%.json}.info"
if [[ ${name,,} == *sunderland* ]] || { [ -f "$info" ] && grep -qi sunderland -- "$info"; }; then echo "Sunderland: no" >&2; exit 1; fi
[ ! -e "$ziel" ] || { echo "$ziel exists already" >&2; exit 1; }
[[ $ziel/ != "$(dirname -- "$quelle")"/* && $ziel != *"/.local/share/"* ]] || { echo "the copy needs a folder of its own" >&2; exit 1; }
cd "$(dirname -- "$0")/.."
vorher=$(sha256sum < "$quelle")
mkdir -p -- "$ziel"
cp --reflink=auto -- "$quelle" "$ziel/$name.json"
[ -d "${quelle%.json}" ] && cp -a --reflink=auto -- "${quelle%.json}" "$ziel/$name"
rc=0
CALCIOM_KARRIEREN="$ziel" CALCIOM_KOPIE="$ziel/$name.json" \
    cargo test --release --offline -j 4 -- game::vergangene_spiele::pruefweg_kopie --ignored --exact --nocapture 2>&1 | tee "$ziel/bericht.txt" || rc=$?
grep -q "1 passed" "$ziel/bericht.txt" || { echo "the check did not run or failed" >&2; rc=1; }
[ "$vorher" = "$(sha256sum < "$quelle")" ] && echo "original unchanged" || { echo "ORIGINAL CHANGED" >&2; rc=1; }
exit $rc
