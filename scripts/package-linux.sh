#!/bin/sh
# Builds the package of sss-zine for Linux in target/debian.
# The package is a deb file for Debian and Ubuntu.
# Run it on Linux from any folder.
#
# It needs cargo-deb (https://github.com/kornelski/cargo-deb): cargo install cargo-deb --locked
# The table [package.metadata.deb] in crates/sss-zine/Cargo.toml tells what goes into the package.
set -eu

if [ "$(uname -s)" != Linux ]; then
    echo "package-linux.sh runs only on Linux" >&2
    exit 1
fi

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

cargo deb -p sss-zine
