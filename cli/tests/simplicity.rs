// SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>
//
// SPDX-License-Identifier: MIT

//! The ratchets of `doc/simplicity.md`. Each count must equal its ceiling, so lowering one is a
//! commit that lowers the ceiling with it, and raising one fails here and is a decision.

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The workspace's crates, by directory.
fn crates() -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(root())
        .expect("the workspace")
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.join("Cargo.toml").exists())
        .collect();
    found.sort();
    assert!(found.len() > 1, "found {found:?}");
    found
}

fn sources(dir: &Path, out: &mut Vec<(PathBuf, String)>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = std::fs::read_to_string(&path).expect("reads");
            out.push((path, text));
        }
    }
}

/// Rule 3: a cargo feature is a second program nobody tests, until someone named needs it.
#[test]
fn no_crate_has_a_cargo_feature() {
    for krate in crates() {
        let manifest = std::fs::read_to_string(krate.join("Cargo.toml")).expect("reads");
        assert!(
            !manifest.lines().any(|line| line.trim() == "[features]"),
            "{} has cargo features (doc/simplicity.md, rule 3)",
            krate.display()
        );
    }
}

/// Functions longer than this, and the lines of the longest one, over every crate.
const LONG: usize = 100;
const LONG_FUNCTIONS: usize = 2;
const LONGEST_FUNCTION: usize = 204;

#[test]
fn long_functions_only_get_shorter() {
    let mut files = Vec::new();
    for krate in crates() {
        sources(&krate.join("src"), &mut files);
    }
    let mut long: Vec<(usize, String)> = files
        .iter()
        .flat_map(|(path, text)| {
            functions(text)
                .into_iter()
                .map(move |(name, lines)| (lines, format!("{}: {name}", path.display())))
        })
        .filter(|(lines, _)| *lines > LONG)
        .collect();
    long.sort();
    long.reverse();
    let longest = long.first().map_or(0, |(lines, _)| *lines);
    assert!(
        (long.len(), longest) == (LONG_FUNCTIONS, LONGEST_FUNCTION),
        "{} functions of more than {LONG} lines, the longest {longest}; the ceilings are \
         {LONG_FUNCTIONS} and {LONGEST_FUNCTION}. Split what grew, or lower the ceiling:\n{long:#?}",
        long.len(),
    );
}

/// Every function's name and length, from its `fn` line to the brace that closes it: in formatted
/// code, the first `}` alone at the same depth.
fn functions(text: &str) -> Vec<(String, usize)> {
    let lines: Vec<&str> = text.lines().collect();
    let depth = |line: &str| line.len() - line.trim_start().len();
    let mut found = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        let mut words = line.split_whitespace();
        let qualifier = |word: &&str| {
            word.starts_with("pub")
                || matches!(
                    *word,
                    "const" | "async" | "unsafe" | "extern" | "\"system\""
                )
        };
        // A body on the same line, or none at all, is no length worth counting.
        if words.find(|word| !qualifier(word)) != Some("fn") || line.ends_with([';', '}']) {
            continue;
        }
        let name = words.next().unwrap_or_default();
        let name = name.split(['(', '<']).next().unwrap_or_default();
        // A signature over several lines with no body ends in `;` at its own depth.
        let end = lines[at..]
            .iter()
            .position(|end| depth(end) == depth(line) && (end.trim() == "}" || end.ends_with(';')));
        if let Some(end) = end
            && lines[at + end].trim() == "}"
        {
            found.push((name.to_owned(), end + 1));
        }
    }
    found
}

#[test]
fn a_function_is_measured_to_its_own_brace() {
    let text = "impl A {\n    pub(crate) fn a(\n        x: u8,\n    ) {\n        if x {\n        }\n    }\n}\nfn b();\nfn c() {}\n";
    assert_eq!(functions(text), [("a".to_owned(), 6)]);
}
