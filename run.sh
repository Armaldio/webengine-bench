#!/usr/bin/env bash
# One entry point:  ./run.sh [--engine cef|servo|qt|chromium|wpe|all] [--mode software|gpu] [--runs N] [--quick]
#                           [--extra-flags "<chromium switches>" --tag <name>] [--out DIR]
# Results: results/<machine-id>/<UTC date>/<engine>.<mode>[-tag].json, machine.json, screenshots/, REPORT-<mode>.md
set -euo pipefail
cd "$(dirname "$0")"
ENGINE=all MODE=software RUNS=3; EXTRA=(); OUT=""
die(){ echo "run.sh: $*" >&2; exit 2; }
while [ $# -gt 0 ]; do case "$1" in
  --engine) ENGINE="$2"; shift 2;; --mode) MODE="$2"; shift 2;; --runs) RUNS="$2"; shift 2;;
  --quick) RUNS=1; EXTRA+=(--duration 4 --warmup 2 --ns 1000,5000); shift;;
  --extra-flags) EXTRA+=("--extra-flags=$2"); shift 2;; --tag) EXTRA+=("--tag=$2"); shift 2;;
  --out) OUT="$2"; shift 2;;
  -h|--help) sed -n 2,5p "$0"; exit 0;;
  *) die "unknown argument '$1' (see --help)";; esac; done
case "$MODE" in software|gpu) ;; *) die "--mode must be software or gpu";; esac
case "$ENGINE" in cef|servo|qt|chromium|wpe|all) ;; *) die "--engine must be cef|servo|qt|chromium|wpe|all";; esac
command -v python3 >/dev/null || die "python3 is required"
[ "$(python3 -c 'import sys;print(sys.version_info>=(3,9))')" = True ] || die "python3 >= 3.9 is required"
[ -s page/vendor/pixi.min.js ] || die "page/vendor/pixi.min.js missing (it is committed; re-run ./setup.sh)"
if [ "$MODE" = software ]; then command -v Xvfb >/dev/null || die "software mode needs Xvfb (xvfb package) when there is no display"
else [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ] || die "gpu mode needs a real display: set DISPLAY (e.g. DISPLAY=:0) or WAYLAND_DISPLAY; headless-EGL is not wired up"; fi
engines=(cef servo qt chromium wpe); [ "$ENGINE" = all ] || engines=("$ENGINE")
for e in "${engines[@]}"; do
  case "$e" in
    cef) [ -d engines/cef ] || die "engine 'cef' not set up — run ./setup.sh cef"
         [ -x build/cef/cefhost/cefhost ] || { echo "run.sh: building the CEF host (first run)…"; ./build-cef-host.sh; };;
    servo) [ -x engines/servo/servoshell ] && [ -d engines/servo-gst/lib ] || die "engine 'servo' not set up — run ./setup.sh servo";;
    wpe) [ -x engines/wpe/WPEWebDriver ] || die "engine 'wpe' not set up — run ./setup.sh wpe";;
    qt) [ -x engines/qt-venv/bin/python ] || die "engine 'qt' not set up — run ./setup.sh qt";;
    chromium) [ -x engines/electron/electron ] || die "engine 'chromium' (Electron baseline) not set up — run ./setup.sh chromium";;
  esac
done
MID=$(python3 harness/bench.py --print-machine-id --mode "$MODE")
[ -n "$OUT" ] || OUT="results/$MID/$(date -u +%F)"
mkdir -p "$OUT"
echo "run.sh: machine=$MID mode=$MODE engines=${engines[*]} runs=$RUNS out=$OUT"
for e in "${engines[@]}"; do
  python3 harness/bench.py --engine "$e" --mode "$MODE" --runs "$RUNS" --out "$OUT" "${EXTRA[@]}" || echo "run.sh: engine '$e' FAILED (see above); continuing" >&2
done
python3 harness/report.py "$OUT" --mode "$MODE" > "$OUT/REPORT-$MODE.md" && echo "run.sh: wrote $OUT/REPORT-$MODE.md"
