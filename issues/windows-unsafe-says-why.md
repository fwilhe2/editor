<!--
SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>

SPDX-License-Identifier: MIT
-->

# Every `unsafe` block in the Windows shell says why it is sound

## Problem

`AGENTS.md` asks each new `unsafe` block for a `// SAFETY:` comment. `ui_mac/` has one on every block;
`ui_win32/src/gdi.rs`, `ui_win32/src/win.rs` and `ui_win32/src/main.rs` are older than the rule and
mostly have none.

## Proposal

Write them, then turn on `clippy::undocumented_unsafe_blocks` in the workspace lints, which holds the
rule from then on. A block whose comment is hard to write is the one to look at.

## To do

- [ ] `gdi.rs`, `win.rs`, `main.rs`:
      `cargo clippy -p quill-win32 --target x86_64-pc-windows-msvc -- -W clippy::undocumented_unsafe_blocks`
- [ ] The lint in `Cargo.toml`, and the sentence in `AGENTS.md`.
