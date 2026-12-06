#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked -p veispace_uniffi
case "$(uname -s)" in
  Darwin) lib=target/debug/libveispace_uniffi.dylib ;;
  Linux) lib=target/debug/libveispace_uniffi.so ;;
  *) exit 2 ;;
esac
for language in swift kotlin; do
  cargo run --locked -p veispace_uniffi --features generator --bin veispace-bindgen -- \
    generate --library "$lib" --language "$language" --out-dir "target/bindings/$language"
done
