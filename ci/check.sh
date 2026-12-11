#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
source ci/native-resource-preflight.sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo build --locked --workspace
cargo test --locked --workspace
cargo build --locked --target wasm32-unknown-unknown -p veispace_wasm -p veispace_flutter
