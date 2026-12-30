#!/bin/sh
# Builds the mod and packs it as dist/pops-and-bangs-<version>.zip, to be unpacked into PengVIn's mods folder.
set -e
cd "$(dirname "$0")"
cargo build --release --locked
version=$(sed -n 's/^version = "\(.*\)"/\1/p' mod.toml)
rm -rf dist
mkdir -p dist/pops-and-bangs
cp target/release/libpops_and_bangs.so mod.toml LICENSE THIRD-PARTY.md dist/pops-and-bangs/
# Without the videos: the launcher shows this file too, and can't play them.
awk '/^## /{skip = ($0 == "## Preview")} !skip' README.md > dist/pops-and-bangs/README.md
cd dist
python3 -m zipfile -c "pops-and-bangs-$version.zip" pops-and-bangs/
sha256sum "pops-and-bangs-$version.zip"
