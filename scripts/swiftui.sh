#!/bin/zsh
set -e
cd "${0:A:h:h}"

command -v swift >/dev/null || { echo "Xcode is needed: https://developer.apple.com/xcode"; exit 1 }
exec swift run --package-path galerie/apple GabaritGallery "$@"
