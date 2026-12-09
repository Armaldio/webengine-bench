#!/usr/bin/env bash
# Download + verify (SHA-256 from versions.lock) + unpack the engines into engines/ (git-ignored).
# Usage: ./setup.sh [cef|servo|qt|chromium|wpe|all]   (default: all). Idempotent.
set -euo pipefail
cd "$(dirname "$0")"
WHAT="${1:-all}"
DL=engines/dl; mkdir -p "$DL"
need(){ command -v "$1" >/dev/null || { echo "setup: missing prerequisite '$1'" >&2; exit 2; }; }
need curl; need sha256sum; need tar; need python3; need unzip

lock(){ grep -v '^#' versions.lock | awk -F'|' -v n="$1" '$1==n{print}'; }
fetch(){ # name
  local row file sha url; row=$(lock "$1"); [ -n "$row" ] || { echo "setup: '$1' not in versions.lock" >&2; exit 2; }
  IFS='|' read -r _ _ file sha url <<<"$row"
  if [ ! -s "$DL/$file" ]; then
    local free_mb; free_mb=$(df -Pm . | awk 'NR==2{print $4}')
    echo "setup: downloading $1 (free disk: ${free_mb} MB)"; curl -fL --retry 3 -o "$DL/$file" "$url"
  fi
  echo "$sha  $DL/$file" | sha256sum -c --quiet - || { echo "setup: SHA-256 MISMATCH for $file — deleting" >&2; rm -f "$DL/$file"; exit 3; }
  echo "setup: $1 verified"
}
free_archive(){ [ "${KEEP_ARCHIVES:-0}" = 1 ] || rm -f "$DL/$1"; }

setup_pixi(){ fetch pixijs
  if [ ! -s page/vendor/pixi.min.js ]; then
    tmp=$(mktemp -d); tar -xzf "$DL/pixi.tgz" -C "$tmp" package/dist/pixi.min.js package/LICENSE
    cp "$tmp/package/dist/pixi.min.js" page/vendor/pixi.min.js; cp "$tmp/package/LICENSE" page/vendor/PIXI-LICENSE; rm -rf "$tmp"
  fi; }

setup_cef(){ fetch cef
  if [ ! -d engines/cef ]; then mkdir -p engines/cef && tar -xjf "$DL/cef.tar.bz2" -C engines/cef --strip-components=1; fi
  free_archive cef.tar.bz2; }

setup_wpe(){ fetch wpe
  if [ ! -d engines/wpe/bin ]; then mkdir -p engines/wpe && tar -xJf "$DL/wpe.tar.xz" -C engines/wpe; fi
  free_archive wpe.tar.xz; }

setup_servo(){ fetch servo
  if [ ! -d engines/servo ]; then mkdir -p engines/servo && tar -xzf "$DL/servo.tar.gz" -C engines/servo --strip-components=1; fi
  free_archive servo.tar.gz
  # servoshell links GStreamer dynamically; there is no root, so a pinned user-level conda-forge env supplies it.
  if [ ! -d engines/servo-gst/lib ]; then
    fetch micromamba; cp "$DL/micromamba" engines/micromamba; chmod +x engines/micromamba
    MAMBA_ROOT_PREFIX="$PWD/engines/mamba-root" engines/micromamba create -y -q -p engines/servo-gst --file locks/servo-gst.explicit.txt
    rm -rf engines/mamba-root engines/micromamba   # package cache + tool are not needed to run
  fi
  free_archive micromamba; }

setup_chromium(){ fetch electron
  if [ ! -d engines/electron ]; then mkdir -p engines/electron && unzip -q "$DL/electron.zip" -d engines/electron; chmod +x engines/electron/electron; fi
  free_archive electron.zip; }

setup_qt(){ for n in pyside6 pyside6-essentials pyside6-addons pyside6-webengine shiboken6; do fetch $n; done
  if [ ! -d engines/qt-venv ]; then
    python3 -m venv engines/qt-venv
    engines/qt-venv/bin/pip install -q --no-index --no-deps "$DL"/*.whl
  fi
  [ "${KEEP_ARCHIVES:-0}" = 1 ] || rm -f "$DL"/*.whl; }

setup_pixi
case "$WHAT" in
  cef) setup_cef;; servo) setup_servo;; wpe) setup_wpe;; qt) setup_qt;; chromium) setup_chromium;;
  all) setup_cef; setup_servo; setup_qt; setup_chromium; setup_wpe;;
  *) echo "usage: $0 [cef|servo|qt|chromium|wpe|all]" >&2; exit 2;;
esac
echo "setup: done"
