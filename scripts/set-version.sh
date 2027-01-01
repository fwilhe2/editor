#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>
#
# SPDX-License-Identifier: MIT
#
# scripts/set-version.sh <version> — the version, everywhere it is written:
#
#   * the workspace version every crate inherits, and Cargo.lock's entries for those crates;
#   * the Windows version block and manifest, the number alone: Windows takes four integers;
#   * the AppStream metainfo, for a release only: a software centre lists releases, not `-dev`.
#
# cli/tests/packaging.rs fails when they disagree. Only the release workflow runs this, but for the
# one time a person raises the version by hand (doc/releasing.md).

set -euo pipefail

version="${1:?usage: scripts/set-version.sh <version>}"
[[ "$version" =~ ^([0-9]+)\.([0-9]+)\.([0-9]+)(-dev)?$ ]] || {
    echo "set-version: '$version' is not X.Y.Z or X.Y.Z-dev" >&2
    exit 2
}
dots="${BASH_REMATCH[1]}.${BASH_REMATCH[2]}.${BASH_REMATCH[3]}.0"
commas="${dots//./,}"
dev="${BASH_REMATCH[4]}"
cd "$(dirname "$0")/.."

# The first `version` in the manifest is the workspace's.
sed -i -E "0,/^version = /s/^version = \".*\"/version = \"$version\"/" Cargo.toml
sed -i -E \
    -e "s/^((FILE|PRODUCT)VERSION +)[0-9,]+/\1$commas/" \
    -e "s/(VALUE \"(File|Product)Version\", +\")[0-9.]+/\1$dots/" \
    ui_win32/data/app.rc
sed -i -E "s/(<assemblyIdentity type=\"win32\" name=\"Quill[^\"]*\" version=\")[0-9.]+/\1$dots/" ui_win32/data/app.manifest
if [ -z "$dev" ]; then
    sed -i -E "s/<release version=\"[^\"]*\" date=\"[^\"]*\"/<release version=\"$version\" date=\"$(date -u +%F)\"/" \
        ui_gtk/data/*.metainfo.xml
fi
cargo update --quiet --workspace
