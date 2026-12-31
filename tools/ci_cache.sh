#!/usr/bin/env bash
# Prepares a fresh checkout for a cache of `target`, and prints the name of the cache that fits.
#
# Cargo tells by the dates of its files whether a package in this repository has changed, and after a
# checkout all of them are new. For our copy of wgpu-hal that meant building it and half of Bevy again
# each time. So its files get an old date here. A cache made from other files in third_party must then
# never be used: their contents are the first part of the name. The second is Cargo.lock without our own
# version, so that a release doesn't need a new cache, and the version of Rust, for another one can use
# nothing of it.
set -euo pipefail
cd "$(dirname "$0")/.."
find third_party -exec touch -d 2020-01-01 {} +
ours="$(git ls-files -s third_party | sha256sum | cut -c1-12)"
theirs="$({ sed '/^name = "game3/{n;d}' Cargo.lock; sed '/^version = /d' Cargo.toml; rustc -V; } | sha256sum | cut -c1-12)"
echo "ours=$ours"
echo "all=$ours-$theirs"
