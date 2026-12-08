#!/usr/bin/env bash
# Build the minimal C++ CEF off-screen host (harness/cef) against engines/cef with cmake + ninja + gcc.
# cmake/ninja come from the system or from a user-level venv (.tools/venv, pip) — no root needed.
set -euo pipefail
cd "$(dirname "$0")"
[ -d engines/cef ] || { echo "build-cef-host: engines/cef missing — run ./setup.sh cef first" >&2; exit 2; }
command -v g++ >/dev/null || { echo "build-cef-host: g++ is required (install build-essential / base-devel)" >&2; exit 2; }
if ! command -v cmake >/dev/null || ! command -v ninja >/dev/null; then
  [ -x .tools/venv/bin/cmake ] || { python3 -m venv .tools/venv && .tools/venv/bin/pip install -q cmake ninja; }
  export PATH="$PWD/.tools/venv/bin:$PATH"
fi
[ -f engines/cef-stripped/libcef.so ] || true
cmake -S harness/cef -B build/cef -G Ninja -DCMAKE_BUILD_TYPE=Release >/dev/null
ninja -C build/cef -j"$(nproc)"
echo "build-cef-host: built build/cef/cefhost/cefhost"
