#!/usr/bin/env sh
set -eu

if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust/Cargo is required. Install it from https://rustup.rs" >&2
  exit 1
fi

cargo build --release --target x86_64-unknown-linux-gnu
printf '\nBuilt: %s\n' "$(pwd)/target/x86_64-unknown-linux-gnu/release/terminal-piano"
