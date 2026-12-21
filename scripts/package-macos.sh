#!/bin/sh
# Builds the package of sss-zine for macOS in target/release.
# The package is a zip file that holds sss-zine.app.
# Run it on macOS from any folder.
#
# The app gets an ad-hoc signature. It is not signed with a certificate, and Apple has not notarized it.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

scripts/bundle-macos.sh > /dev/null

pkgid=$(cargo pkgid -p sss-zine)
version=${pkgid##*[#@]}
release=${CARGO_TARGET_DIR:-target}/release
app=$release/sss-zine.app
zip=$release/sss-zine-$version-macos-$(uname -m).zip

codesign --force --deep --sign - "$app"
codesign --verify --deep --strict "$app"

rm -f "$zip"
ditto -c -k --keepParent "$app" "$zip"

echo "$zip"
