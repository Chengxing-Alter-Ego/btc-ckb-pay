#!/bin/sh
# Export the pinned sources without touching the source checkout.
set -eu
repo="${1:?supply a btc-ckb-kit checkout}"
base=d51a5ff58584c2e7e99748ce7a8a697dfc898a63
digest=d29fd617f23b7a120483cd133b06320116249a60
mkdir -p build
dir=$(mktemp -d build/kit.XXXXXXXX)
export_at() {
    git -C "$repo" archive "$@" > "$dir/src.tar"
    tar xf "$dir/src.tar" -C "$dir"
    unlink "$dir/src.tar"
}
export_at "$base" crates Cargo.toml vectors tests
export_at "$digest" crates/btc-tx
export_at ed0508ce40f0049ea6e92bf243557d1f2c060d5d packages/bitcoin
test ! -e build/kit
mv "$dir" build/kit
