// SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>
//
// SPDX-License-Identifier: MIT

//! Stamps the commit, whether the tree was clean, and the profile into what every front-end's
//! `--version` prints (`core/src/build_info.rs`). One build script for the whole workspace, since
//! every binary already depends on the core.
//!
//! The commit's date rather than the clock's, so that two builds of one commit are the same bytes.
//!
//! *ponytail:* no `rerun-if-changed`, so cargo runs this again when a file of the core changes and
//! not when `HEAD` moves: a debug build after a commit that touched only a shell still names the
//! commit before it. Watching `.git/HEAD` would fix that by recompiling every crate after every
//! commit. Release builds start clean in CI and are right.

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    output.status.success().then(|| text.trim().to_owned())
}

fn main() {
    let unknown = || "unknown".to_owned();
    let commit = git(&["rev-parse", "--short", "HEAD"]).unwrap_or_else(unknown);
    let date = git(&["show", "-s", "--format=%cs", "HEAD"]).unwrap_or_else(unknown);
    let tree = match git(&["status", "--porcelain"]) {
        Some(status) if status.is_empty() => "clean",
        Some(_) => "dirty",
        None => "unknown",
    };
    let profile = std::env::var("PROFILE").unwrap_or_else(|_| unknown());
    println!("cargo:rustc-env=QUILL_BUILD_COMMIT={commit}");
    println!("cargo:rustc-env=QUILL_BUILD_DATE={date}");
    println!("cargo:rustc-env=QUILL_BUILD_TREE={tree}");
    println!("cargo:rustc-env=QUILL_BUILD_PROFILE={profile}");
}
