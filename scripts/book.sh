#!/usr/bin/env bash

set -euo pipefail

project_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
mdbook="$project_root/tools/bin/mdbook.exe"

usage() {
    cat <<'EOF'
Usage: bash scripts/book.sh <command> [options]

Commands:
  build                 Build the static book (default).
  serve                 Serve the book locally and rebuild on changes.
  clean                 Remove the default build output.
  test                  Build trpl and test Rust examples in the book.
  version               Print the mdBook version.

Options:
  -o, --open            Open the book in the default browser (build, serve).
  -d, --output <dir>    Write output to a directory (build, serve).
  -p, --port <number>   Port for the local server (serve; default: 3000).
      --native-watcher  Use the native file watcher (serve).
  -c, --chapter <file>  Test one chapter only (test).
  -h, --help            Show this help.
EOF
}

fail() {
    printf 'Error: %s\n' "$*" >&2
    exit 1
}

[[ -f "$mdbook" ]] || fail "mdbook.exe was not found at $mdbook"

command="${1:-build}"
if [[ $# -gt 0 ]]; then
    shift
fi

open=false
output=""
port=3000
native_watcher=false
chapter=""

while [[ $# -gt 0 ]]; do
    case "$1" in
        -o|--open)
            open=true
            ;;
        -d|--output)
            [[ $# -ge 2 ]] || fail "$1 requires a directory"
            output="$2"
            shift
            ;;
        -p|--port)
            [[ $# -ge 2 ]] || fail "$1 requires a port number"
            port="$2"
            shift
            ;;
        --native-watcher)
            native_watcher=true
            ;;
        -c|--chapter)
            [[ $# -ge 2 ]] || fail "$1 requires a chapter path"
            chapter="$2"
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            fail "unknown option: $1"
            ;;
    esac
    shift
done

cd "$project_root"

case "$command" in
    build)
        arguments=(build)
        [[ -n "$output" ]] && arguments+=(--dest-dir "$output")
        [[ "$open" == true ]] && arguments+=(--open)
        "$mdbook" "${arguments[@]}"
        ;;
    serve)
        arguments=(serve --port "$port")
        [[ -n "$output" ]] && arguments+=(--dest-dir "$output")
        [[ "$open" == true ]] && arguments+=(--open)
        [[ "$native_watcher" == true ]] && arguments+=(--watcher native)
        "$mdbook" "${arguments[@]}"
        ;;
    clean)
        [[ -z "$output" && "$open" == false && "$port" == 3000 && "$native_watcher" == false && -z "$chapter" ]] \
            || fail "clean does not accept options"
        "$mdbook" clean
        ;;
    test)
        [[ -z "$output" && "$open" == false && "$port" == 3000 && "$native_watcher" == false ]] \
            || fail "test only accepts --chapter"
        (
            cd packages/trpl
            cargo build
        )
        arguments=(test --library-path packages/trpl/target/debug/deps)
        [[ -n "$chapter" ]] && arguments+=(--chapter "$chapter")
        "$mdbook" "${arguments[@]}"
        ;;
    version)
        [[ -z "$output" && "$open" == false && "$port" == 3000 && "$native_watcher" == false && -z "$chapter" ]] \
            || fail "version does not accept options"
        "$mdbook" --version
        ;;
    -h|--help|help)
        usage
        ;;
    *)
        usage >&2
        fail "unknown command: $command"
        ;;
esac
