#!/usr/bin/env sh
set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
cd "$ROOT"

if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust/Cargo is required. Install it from https://rustup.rs" >&2
  exit 1
fi
if ! command -v curl >/dev/null 2>&1; then
  echo "curl is required to download the piano SoundFont." >&2
  exit 1
fi

SF2_URL="https://raw.githubusercontent.com/mrbumpy409/GeneralUser-GS/main/GeneralUser-GS.sf2"
SF2_SHA256="9575028c7a1f589f5770fccc8cff2734566af40cd26ed836944e9a5152688cfe"
curl --fail --location --retry 3 "$SF2_URL" -o GeneralUser-GS.sf2
printf '%s  %s\n' "$SF2_SHA256" "GeneralUser-GS.sf2" | sha256sum --check

cargo build --release --target x86_64-unknown-linux-gnu
./target/x86_64-unknown-linux-gnu/release/terminal-piano --self-test

mkdir -p dist
cp target/x86_64-unknown-linux-gnu/release/terminal-piano dist/terminal-piano-linux-x86_64
cp GeneralUser-GS.sf2 README.md LICENSE LICENSE-GENERALUSER-GS.txt dist/
tar -C dist -czf terminal-piano-linux-x86_64.tar.gz .
echo "Package created: $ROOT/dist/terminal-piano-linux-x86_64.tar.gz"
