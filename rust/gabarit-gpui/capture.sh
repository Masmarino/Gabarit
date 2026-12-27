#!/bin/sh
# Pictures of the gallery's window, light and dark (macOS).
#   ./capture.sh <folder> <component>…      one picture per appearance: <component>-light.png, <component>-dark.png
#   GROUND=aurore ./capture.sh <folder> …   on an ambiance: <component>-aurore.png
#   HEIGHT=1100 ./capture.sh <folder> …     a taller window
set -e
[ $# -ge 2 ] || { sed -n '2,5p' "$0"; exit 1; }
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$1"
out=$(cd "$1" && pwd); shift

tools=$(mktemp -d)
trap 'rm -rf "$tools"' EXIT
cat > "$tools/window.swift" <<'SWIFT'
import CoreGraphics
let pid = Int(CommandLine.arguments[1])
let windows = CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as? [[String: Any]] ?? []
func area(_ window: [String: Any]) -> Double {
    let bounds = window[kCGWindowBounds as String] as? [String: Double] ?? [:]
    return (bounds["Width"] ?? 0) * (bounds["Height"] ?? 0)
}
let own = windows.filter {
    ($0[kCGWindowOwnerPID as String] as? Int) == pid && ($0[kCGWindowLayer as String] as? Int) == 0
}
if let window = own.max(by: { area($0) < area($1) }) {
    print(window[kCGWindowNumber as String]!)
}
SWIFT
swiftc -O "$tools/window.swift" -o "$tools/window"
cd "$here"
cargo build --quiet --bin galerie
gallery=${CARGO_TARGET_DIR:-target}/debug/galerie

capture() { # component, name of the picture, options
    page=$1; picture=$out/$2.png; shift 2
    "$gallery" --page "$page" --height "${HEIGHT:-780}" "$@" &
    pid=$!
    sleep "${WAIT:-3}"
    id=$("$tools/window" $pid)
    taken=
    if [ -n "$id" ] && screencapture -o -x -l "$id" "$picture"; then taken=yes; fi
    kill $pid 2>/dev/null || true
    wait $pid 2>/dev/null || true
    [ -n "$taken" ] || { echo "no picture of $page: does the page exist, is the screen unlocked?" >&2; exit 1; }
    echo "$picture"
}

for page in "$@"; do
    if [ -n "$GROUND" ]; then
        capture "$page" "$page-$GROUND" --ground "$GROUND"
    else
        capture "$page" "$page-light" --light
        capture "$page" "$page-dark" --dark
    fi
done
