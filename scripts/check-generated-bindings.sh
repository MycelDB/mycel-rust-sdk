#!/usr/bin/env bash
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
[[ $# == 1 ]] || { echo 'usage: check-generated-bindings.sh <api-checkout>' >&2; exit 2; }
api_root=$(cd -- "$1" && pwd -P)
bash "$root/scripts/check-api-pin.sh" verify "$api_root"
[[ -f $root/Cargo.lock ]] || { echo 'Resolve the candidate Cargo.lock before checking bindings.' >&2; exit 1; }

# Generate in a source archive with its own target and no existing outputs.
# This leaves the candidate checkout and its lockfile untouched.
scratch=$(mktemp -d "${TMPDIR:-/tmp}/mycel-rust-regenerate.XXXXXXXX")
trap 'rm -rf -- "$scratch"' EXIT
mkdir "$scratch/sdk"
git -C "$root" archive HEAD -- Cargo.toml Makefile crates | tar -xf - -C "$scratch/sdk"
cp "$root/Cargo.lock" "$scratch/sdk/Cargo.lock"
cd "$scratch/sdk"
mv crates/mycel/gen/rust "$scratch/expected"
MYCEL_API_ROOT="$api_root" CARGO_TARGET_DIR="$scratch/target" make generate
cmp "$root/Cargo.lock" Cargo.lock
diff -qr "$scratch/expected" crates/mycel/gen/rust
printf 'Regenerated bindings match committed output.\n'
