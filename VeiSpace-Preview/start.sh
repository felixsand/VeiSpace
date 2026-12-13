#!/bin/bash
set -eu
mode=${1:-live}
here=$(cd "$(dirname "$0")" && pwd)
if [ ! -d target/standard-tcp-build/debug/deps ]; then
  cd "$here/.."
fi
deps="$PWD/target/standard-tcp-build/debug/deps"
libs=()
for name in tokio veilid_core loro ciborium zeroize; do
  set -- "$deps"/lib"$name"-*.rlib
  if [ "$#" != 1 ] || [ ! -f "$1" ]; then
    echo "Expected one compiled $name library in the previous standard TCP project." >&2
    exit 2
  fi
  libs+=(--extern "$name=$1")
done
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
rustc --edition 2021 -L "dependency=$deps" "${libs[@]}" "$here/peer.rs" -o "$scratch/peer"
python3 "$here/preview.py" "$scratch/peer" "$mode"
