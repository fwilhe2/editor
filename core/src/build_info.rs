// SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>
//
// SPDX-License-Identifier: MIT

//! Which build this is, as `core/build.rs` stamped it: what every `--version` prints and every
//! About box shows, so that a bug report names a commit and a release can be held to its tag.

/// The commit this was built from, shortened; `unknown` outside a git checkout.
pub const COMMIT: &str = env!("QUILL_BUILD_COMMIT");

/// Three lines: the version and profile, the commit and its tree, the commit's date.
pub const DESCRIPTION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    " (",
    env!("QUILL_BUILD_PROFILE"),
    " build)\ncommit: ",
    env!("QUILL_BUILD_COMMIT"),
    " (",
    env!("QUILL_BUILD_TREE"),
    " git tree)\ndate:   ",
    env!("QUILL_BUILD_DATE"),
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_says_its_version_commit_and_tree() {
        let lines: Vec<&str> = DESCRIPTION.lines().collect();
        assert!(lines[0].starts_with(crate::VERSION), "{DESCRIPTION}");
        assert!(lines[0].ends_with(" build)"), "{DESCRIPTION}");
        assert!(
            lines[1].starts_with(&format!("commit: {COMMIT} (")),
            "{DESCRIPTION}"
        );
        assert!(lines[2].starts_with("date:   "), "{DESCRIPTION}");
    }
}
