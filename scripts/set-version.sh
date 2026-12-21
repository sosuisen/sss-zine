#!/bin/sh
# Writes the version of a release tag into the root Cargo.toml and prints the version.
# The tag has the form v1.2.3. The version is the tag without the "v".
#
# Cargo.toml keeps the placeholder version 0.0.0. The version of a release comes only from its tag.
# The release workflow runs this script before it builds. Do not commit the changed Cargo.toml.
#
# An MSI file keeps its version in three numbers.
# The first two are at most 255, and the third is at most 65535.
# So this script refuses a tag with larger numbers, and a tag with a suffix such as v1.2.3-rc.1.
#
# Git for Windows can check out Cargo.toml with CRLF line endings. The script accepts both line endings.
set -eu

tag=${1:?usage: set-version.sh <tag>}

if ! printf '%s\n' "$tag" | grep -Eq '^v(0|[1-9][0-9]{0,2})\.(0|[1-9][0-9]{0,2})\.(0|[1-9][0-9]{0,4})$'; then
    echo "the tag $tag does not have the form v1.2.3" >&2
    exit 1
fi
version=${tag#v}
major=${version%%.*}
patch=${version##*.}
minor=${version#*.}
minor=${minor%.*}
if [ "$major" -gt 255 ] || [ "$minor" -gt 255 ] || [ "$patch" -gt 65535 ]; then
    echo "the tag $tag has a number that an MSI file cannot keep: at most 255.255.65535" >&2
    exit 1
fi

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

cr=$(printf '\r')
sed -i.bak "s/^version = \"0\\.0\\.0\"\\($cr\\{0,1\\}\\)\$/version = \"$version\"\\1/" Cargo.toml
rm Cargo.toml.bak
if [ "$(grep -c "^version = \"$version\"$cr\\{0,1\\}\$" Cargo.toml)" != 1 ]; then
    echo "Cargo.toml does not have the placeholder version 0.0.0" >&2
    exit 1
fi

echo "$version"
