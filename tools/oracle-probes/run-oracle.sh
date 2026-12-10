#!/bin/sh
# Capture expected outputs from real iOS via ipswrun.
#
# Usage: IPSWRUN=/path/to/ipswrun ./run-oracle.sh [release]
# Default release: 18.7.12 on iPhone11,2.
#
# Writes fixtures/expected-ios<release>.txt with the probe's
# CASE lines. ipswrun and everything it fetches are
# development-time oracles only: nothing from the IPSW is
# committed, only the probe's observed text output.
set -e
DIR="$(cd "$(dirname "$0")" && pwd)"
RELEASE="${1:-18.7.12}"
IPSWRUN="${IPSWRUN:-ipswrun}"
PROBE="${2:-$DIR/build/oracle-probes}"
OUT="$DIR/fixtures/expected-ios$RELEASE.txt"
CACHE="${IPSWRUN_CACHE:-$HOME/.cache/ipswrun}"

if [ ! -x "$PROBE" ]; then
  echo "probe binary missing at $PROBE (run build-probe.sh)" >&2
  exit 1
fi

RAW="$(mktemp)"
trap 'rm -f "$RAW"' EXIT
"$IPSWRUN" --device iPhone11,2 --cache "$CACHE" "$RELEASE" "$PROBE" > "$RAW" 2>"$RAW.err" || {
  echo "ipswrun failed; stderr:" >&2
  cat "$RAW.err" >&2
  echo "partial stdout:" >&2
  cat "$RAW" >&2
  exit 1
}
grep '^CASE ' "$RAW" > "$OUT"
if ! grep -q '^CASE done ok$' "$OUT"; then
  echo "probe did not complete under ipswrun; output so far:" >&2
  cat "$OUT" >&2
  cat "$RAW.err" >&2
  exit 1
fi
echo "wrote $OUT ($(wc -l < "$OUT") lines)"
