#!/bin/sh
# Builds the zip file of the default drawing functions in target/release: drawing-functions.zip
# An artist unpacks it into the folder .sss-zine/drawing-functions of the home folder.
# Run it from any folder. It needs the GitHub CLI (gh) and zip.
#
# default-drawing-functions.json lists the plugins: a repository on GitHub and a plugin version.
# For each plugin, the script takes the plugin file from the Release v<plugin version> of the
# repository, and the LICENSE file of the repository at that tag.
# The Release of a plugin is deleted and made again at each push to its repository.
# So a download that fails is tried again after a wait.
#
# drawing-function-bundle checks each plugin in the host and lays out the files of the zip file:
#   <folder>/<namespace>.<name>.wasm
#   LICENSES/<namespace>.<name>-LICENSE
#
# The zip file of an earlier run is removed first. When a step fails, there is no zip file.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

list=default-drawing-functions.json
release=${CARGO_TARGET_DIR:-target}/release
tries=5
wait=30

cargo build --release -p drawing-function-bundle
tool=$release/drawing-function-bundle
zip=$(cd "$release" && pwd)/drawing-functions.zip
rm -f "$zip"

# A new folder each time, so that no file of an earlier run is taken.
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
downloads=$work/downloads
bundle=$work/bundle

# Each try starts with an empty folder, so that no file of a failed try is taken.
download() {
    rm -rf "$3"
    mkdir -p "$3"
    gh release download "$2" --repo "$1" --pattern '*.wasm' --dir "$3" \
        && gh api "repos/$1/contents/LICENSE?ref=$2" -H 'Accept: application/vnd.github.raw' > "$3/LICENSE"
}

"$tool" plan "$list" > "$work/plan.txt"
while IFS="$(printf '\t')" read -r number repository tag; do
    try=1
    until download "$repository" "$tag" "$downloads/$number" < /dev/null; do
        if [ "$try" -ge "$tries" ]; then
            echo "error: the plugin file or the LICENSE of $repository at $tag could not be taken." >&2
            exit 1
        fi
        echo "The download of $repository at $tag failed. Trying again in $wait seconds." >&2
        try=$((try + 1))
        sleep "$wait"
    done
done < "$work/plan.txt"

"$tool" collect "$list" "$downloads" "$bundle" > /dev/null

(cd "$bundle" && zip -r -X "$zip" .)
