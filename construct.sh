#!/usr/bin/env bash
# Load real public Construct 3 games in each engine and screenshot them (see harness/construct-games.txt).
# Usage: ./construct.sh [--engine servo|chromium|wpe|all] [--headed] [--shots 10,25,45] [--games FILE] [--out DIR]
#   --headed  open real windows (Servo without --headless) so a real display / GPU / sound device is used: do this on a normal computer.
set -euo pipefail
cd "$(dirname "$0")"
OUT=""; ARGS=()
while [ $# -gt 0 ]; do case "$1" in --out) OUT="$2"; shift 2;; -h|--help) sed -n 2,5p "$0"; exit 0;; *) ARGS+=("$1"); shift;; esac; done
command -v python3 >/dev/null || { echo "construct.sh: python3 is required" >&2; exit 2; }
MID=$(python3 harness/bench.py --print-machine-id)
[ -n "$OUT" ] || OUT="results/$MID/$(date -u +%F)/construct"
mkdir -p "$OUT"
python3 harness/construct.py --out "$OUT" "${ARGS[@]}"
