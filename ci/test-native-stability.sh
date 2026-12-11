#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
source ci/native-resource-preflight.sh
# Explicit parallelism, even if the caller has RUST_TEST_THREADS set.
for ((cycle=1; cycle<=10; cycle++)); do
    echo "Native parallel regression $cycle/10"
    cargo test --locked --workspace -- --test-threads=4
done
