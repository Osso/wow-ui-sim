#!/usr/bin/env bash
# Accept a Mists `lua-errors` capture only if it equals the committed baseline
# (messages, counts and warning flags).
#
# Usage: scripts/check-mists-lua-errors.sh EXIT_STATUS JSON
#   EXIT_STATUS  of `wow-sim lua-errors`: 0 without entries, 1 with entries

set -euo pipefail

STATUS="$1"
JSON="$2"
BASELINE="$(cd "$(dirname "$0")/.." && pwd)/data/project/baselines/mists-lua-errors.json"

EXPECTED_STATUS="$(jq 'if length == 0 then 0 else 1 end' "$BASELINE")"
if [ "$STATUS" -ne "$EXPECTED_STATUS" ]; then
    echo "ERROR: Mists lua-errors exit status $STATUS, expected $EXPECTED_STATUS: $JSON" >&2
    jq . "$JSON" >&2 || true
    exit 1
fi

if ! diff -u <(jq -S . "$BASELINE") <(jq -S . "$JSON") >&2; then
    echo "ERROR: Mists lua-errors differ from $BASELINE: $JSON" >&2
    exit 1
fi
