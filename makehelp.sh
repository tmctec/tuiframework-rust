#!/bin/sh
set -eu
case "${1:-}" in
    preview-docs)
        cargo=$2
        python=$3
        "$cargo" doc --locked --no-deps
        target=$("$cargo" metadata --format-version 1 --no-deps | "$python" -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')
        printf '%s\n' 'Documentation: http://127.0.0.1:8000/tuiframework/'
        exec "$python" -m http.server 8000 --bind 127.0.0.1 --directory "$target/doc"
        ;;
    *) echo "Usage: makehelp.sh preview-docs CARGO PYTHON" >&2; exit 2 ;;
esac
