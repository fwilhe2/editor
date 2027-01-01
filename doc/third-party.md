<!--
SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>

SPDX-License-Identifier: MIT
-->

# Third-party components and their licences

**Normative for `core/src/third_party/`, `cli/tests/third_party.rs` and every shell's About.**

The programs are built from a hundred and more other people's crates, and nearly every one of their
licences, MIT included, asks for one thing in return: pass the copyright notice and the licence text
on with every copy. A binary in a package is a copy. This is how the template does that, and how it
is kept from going stale.

## The decisions

1. **One list, in the core.** `quill_core::third_party` is every component and its licence files,
   verbatim. Every client reads it, so six shells cannot keep six lists.
2. **Generated, never written by hand.** `cli/tests/third_party.rs` writes
   `core/src/third_party/data.rs` from `cargo metadata`, walked from every workspace member that
   builds a binary or a wasm module, on every platform at once, and from each crate's own licence
   files. Build and dev dependencies are left out, since neither ends up in an artifact. A crate that
   packages no licence file gets the standard text of a licence it states, and a line saying so. What
   cargo cannot see (the Rust standard library, and the day you add one a font, a dictionary or a C
   library) is an `Extra` in that test.
3. **One list for all programs**: the union of what each links. The Windows crates show in the GNOME
   window's About too. For attribution a superset is the safe direction.
4. **Checked by every `cargo test`, and updated by it.** The test fails when the checked-in file
   differs from the one it would write, **and writes the new one as it fails**.
5. **Nothing gets past it.** A crate whose licence cannot be satisfied from `ALLOWED` fails until a
   person has read it. So does a file whose REUSE header names another licence or another copyright
   holder than this project's and that no `Extra` claims: `reuse lint` forces every file to have a
   header, so a vendored font or icon cannot arrive silently.
6. **Advisories are a separate check**: `deny.yml` runs `cargo deny` against RustSec on every push
   and weekly. It leaves licences to the test, so there is one allow list.

## What is deliberately not on it

- **System libraries linked dynamically** (GTK, libadwaita, glibc; AppKit; the Windows API). They are
  no part of the artifact. The crates that bind them are on the list.
- **The MSVC runtime**, linked statically into `quill-win32.exe` (`.cargo/config.toml`): Microsoft's
  redistribution terms ask for no notice.
- **Build tools**: the compiler, `embed-resource`, `wasm-bindgen-cli`.

## When something changes

- **A dependency added, removed or bumped**: `cargo test -p quill-cli --test third_party` fails once
  and rewrites the list. Read the diff and commit it with the change.
- **A Dependabot pull request**: `dependabot-third-party.yml` commits the list on its branch, which
  needs the `PUSH_TOKEN` secret (`doc/ci.md`). Without it, or after merging one of several open pull
  requests, run `scripts/third-party.sh`: it has Dependabot recreate the ones behind main and pushes
  the list on the rest.
- **A crate under a licence not on `ALLOWED`**: decide whether your project can be distributed with
  it. If so add it, with the decision in the commit message.
- **A file under somebody else's licence**: keep its own header (or annotate it in `REUSE.toml`),
  naming the upstream author, add the text to `LICENSES/`, and claim the path in an `Extra`.
- **Your project's own licence changes**: read `ALLOWED` again. A copyleft licence of your own may let
  you accept more. The test takes your licence from the workspace `Cargo.toml` and your name from its
  own header.

The texts are stored verbatim, about 0.3 MB, on purpose: cutting one down to "the same as the one
above" is how notices come to be missing.
