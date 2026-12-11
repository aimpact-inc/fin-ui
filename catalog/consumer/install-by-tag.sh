#!/bin/sh
# Installs fin-ui into a copy of this app in <dir>/app as a consumer does: `nsh add` by git tag. The tag is
# v<Cargo.toml version> on a repository in <dir>/fin-ui holding this checkout's tracked files at HEAD, since the
# release tag on GitHub only exists after the release. Then run `nsh check` and `nsh test` in <dir>/app.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
mkdir -p "$1"
dir=$(cd "$1" && pwd)
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -n 1)
rm -rf "$dir/fin-ui" "$dir/app"
mkdir -p "$dir/fin-ui" "$dir/app"
git -C "$root" archive HEAD | tar -x -C "$dir/fin-ui"
git -C "$dir/fin-ui" init -q
git -C "$dir/fin-ui" add -A
git -C "$dir/fin-ui" -c user.name=fin-ui -c user.email=fin-ui@localhost commit -q -m "fin-ui $version"
git -C "$dir/fin-ui" tag "v$version"
cp "$here/nsh.json" "$dir/app/"
# nsh add starts a background build for `nsh run` when the app has an entry; add the sources after it.
(cd "$dir/app" && nsh add "file://$dir/fin-ui" --tag "v$version")
cp "$here/App.tsx" "$here/App.test.tsx" "$here/tsconfig.json" "$dir/app/"
