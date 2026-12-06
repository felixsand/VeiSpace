#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --target wasm32-unknown-unknown -p veispace_flutter
wasm-bindgen --target no-modules --out-dir examples/flutter_notes/web/pkg \
  target/wasm32-unknown-unknown/debug/veispace_flutter.wasm
