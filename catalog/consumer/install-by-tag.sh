#!/bin/sh
# Installs fin-ui into a copy of this app in <dir>/app as a consumer does: `nsh add` by git tag. The tag is
# v<Cargo.toml version> on a repository in <dir>/fin-ui-<HEAD> holding this checkout's tracked files at HEAD, since the
# release tag on GitHub only exists after the release; NSH keeps one install per source and version, so each HEAD
# gets a source of its own. Then run `nsh check` and `nsh test` in <dir>/app.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
mkdir -p "$1"
dir=$(cd "$1" && pwd)
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -n 1)
repo=$dir/fin-ui-$(git -C "$root" rev-parse --short HEAD)
rm -rf "$repo" "$dir/app"
mkdir -p "$repo" "$dir/app"
git -C "$root" archive HEAD | tar -x -C "$repo"
git -C "$repo" init -q
git -C "$repo" add -A
git -C "$repo" -c user.name=fin-ui -c user.email=fin-ui@localhost commit -q -m "fin-ui $version"
git -C "$repo" tag "v$version"
cp "$here/nsh.json" "$here/App.tsx" "$here/App.test.tsx" "$here/tsconfig.json" "$dir/app/"
(cd "$dir/app" && nsh add "file://$repo" --tag "v$version")
