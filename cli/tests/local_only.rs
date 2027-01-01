// SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>
//
// SPDX-License-Identifier: MIT

//! **Nothing here talks to another computer.** A document stays where its owner put it, and the
//! programs can say so because this looks for the two ways it could stop being true unnoticed: a
//! network client among the dependencies, and a network API called or turned on in the tree.
//!
//! An application that needs the network takes this file out, and that is a decision somebody
//! makes rather than something a dependency did.

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Crates whose job is talking to another computer: HTTP and WebSocket clients, TLS stacks.
const CLIENTS: &[&str] = &[
    "attohttpc",
    "curl",
    "h2",
    "hyper",
    "isahc",
    "minreq",
    "native-tls",
    "openssl",
    "quinn",
    "reqwest",
    "rustls",
    "tungstenite",
    "ureq",
];

#[test]
fn no_network_client_is_in_the_lockfile() {
    let lock = std::fs::read_to_string(root().join("Cargo.lock")).expect("Cargo.lock");
    let names: Vec<&str> = lock
        .lines()
        .filter_map(|line| line.strip_prefix("name = \"")?.strip_suffix('"'))
        .collect();
    assert!(names.len() > 50, "read {} packages", names.len());
    let found: Vec<_> = names.iter().filter(|n| CLIENTS.contains(n)).collect();
    assert!(found.is_empty(), "network crates in Cargo.lock: {found:?}");
}

/// What opening a connection is spelled like: a browser or Win32 API turned on as a cargo
/// feature, a socket, a downloader started.
const WORDS: &[&str] = &[
    "\"Request\"",
    "\"RequestInit\"",
    "\"XmlHttpRequest\"",
    "\"WebSocket\"",
    "\"EventSource\"",
    "Win32_Networking",
    "std::net",
    "TcpStream",
    "UdpSocket",
    "NSURLSession",
    "fetch_with_",
    "Command::new(\"curl\")",
    "Command::new(\"wget\")",
];

#[test]
fn nothing_turns_on_a_network_api_or_opens_a_socket() {
    let mut files = vec![root().join("Cargo.toml")];
    for entry in std::fs::read_dir(root()).expect("the workspace").flatten() {
        if entry.path().join("Cargo.toml").exists() {
            files.push(entry.path().join("Cargo.toml"));
            sources(&entry.path().join("src"), &mut files);
        }
    }
    assert!(files.len() > 30, "found {} files", files.len());
    let mut offences = Vec::new();
    for path in &files {
        let text = std::fs::read_to_string(path).expect("reads");
        for word in WORDS.iter().filter(|word| text.contains(**word)) {
            offences.push(format!("{}: {word}", path.display()));
        }
    }
    assert!(offences.is_empty(), "{offences:#?}");
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}
