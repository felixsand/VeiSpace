#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER="python3 $PWD/ci/browser_wasm_runner.py"
cargo test --locked -p veispace --target wasm32-unknown-unknown authority_transcript_tests
