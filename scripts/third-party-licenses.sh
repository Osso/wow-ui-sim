#!/bin/sh
# Write the license texts of all crates in a release to one file. The release workflow and the
# Dockerfile call it. A crate with an unknown or not accepted license (`about.toml`) stops it.
set -eu

VERSION=0.9.3

usage() {
    echo "usage: third-party-licenses.sh OUTPUT"
    echo "Install cargo-about $VERSION if it is missing and write the crate licenses to OUTPUT."
}

case "${1:-}" in
    --help | -h) usage; exit 0 ;;
    "" | -*) usage >&2; exit 2 ;;
esac
[ "$#" -eq 1 ] || { usage >&2; exit 2; }

if [ "$(cargo about --version 2>/dev/null)" != "cargo-about $VERSION" ]; then
    cargo install --locked --version "$VERSION" --features cli cargo-about
fi
cargo about generate --fail --locked --workspace --all-features --output-file "$1" about.hbs
grep -q "^- wgpu " "$1" || { echo "$1 does not name the crates" >&2; exit 1; }
