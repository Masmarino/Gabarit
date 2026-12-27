#!/bin/zsh
set -e
cd "${0:A:h:h}/rust/gabarit-gpui"

command -v cargo >/dev/null || export PATH=~/.cargo/bin:$PATH
command -v cargo >/dev/null || { echo "Rust is needed: https://rustup.rs"; exit 1 }
exec cargo run --bin galerie -- "$@"
