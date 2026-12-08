#!/usr/bin/env bash
# usage: ./compare.sh results/<machine-a>[/<date>] results/<machine-b>[/<date>]
exec python3 "$(dirname "$0")/harness/compare.py" "$@"
