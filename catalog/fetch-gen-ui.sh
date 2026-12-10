#!/bin/sh
# Checks gen-ui out at the commits catalog/gen-ui.json pins: `standard` (standard catalog, schemas, test kit) into
# catalog/.gen-ui and `host` (Host admission and registration) into catalog/.gen-ui-host, and installs their
# dependencies. gen-ui is a SHA-256 repository: plain git fetches it by full commit id.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
pin() { node -e "process.stdout.write(require(process.argv[1])[process.argv[2]])" "$here/gen-ui.json" "$1"; }
repo=$(pin repository)
checkout() {
  dir=$here/$1 rev=$2
  if [ "$(git -C "$dir" rev-parse HEAD 2>/dev/null || true)" != "$rev" ]; then
    rm -rf "$dir"
    git init -q --object-format=sha256 "$dir"
    git -C "$dir" fetch -q --depth 1 "$repo" "$rev"
    git -C "$dir" checkout -q --detach FETCH_HEAD
  fi
  (cd "$dir" && bun install --frozen-lockfile >/dev/null 2>&1 || bun install >/dev/null)
}
checkout .gen-ui "$(pin standard)"
checkout .gen-ui-host "$(pin host)"
