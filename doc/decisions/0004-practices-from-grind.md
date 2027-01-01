<!--
SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>

SPDX-License-Identifier: MIT
-->

# Decision: the working practices of grind, in the template

**Status:** accepted and implemented, 2027-01-01.

## Context

[grind](https://github.com/fwilhe2/grind) is developed almost entirely by agents, and what keeps that
working is less its code than what stands around it: a release nobody has to assemble, a to-do list an
agent reads, checks that say no. The template carried grind's architecture
([0003](0003-template.md)) and few of these. They are boilerplate, and grind's owner relicensed what came
over from AGPL to MIT.

## Decision

Taken, each cut to what an application with almost no logic needs:

| Practice | Here |
|---|---|
| One Rust for every machine, moved by Dependabot | `rust-toolchain.toml` |
| Clippy pedantic, `unsafe` denied, lists that only shrink | `Cargo.toml` |
| Every binary held to its version, commit and a clean tree | `core/build.rs`, `.github/scripts/check-version.sh` |
| Every component's licence, generated, in every About | `doc/third-party.md` |
| A release from the changelog, with a dry run | `doc/releasing.md` |
| Lost runners retried without a person | `.github/scripts/reruns.py` |
| Issues as files, and skills for recurring work | `issues/`, `.claude/skills/` |
| Simplicity ratchets, no network, random edits | `cli/tests/`, `core/tests/` |
| Weekly coverage and mutation reports | `.github/workflows/reports.yml` |

## Left out

- **`.msi`, `.pkg`, Flatpak, Homebrew, container images, a WASI build.** Each serves particular users or
  needs an account or a certificate. `doc/releasing.md` says where one goes.
- **Fuzzing, model-checked proofs, a corpus, an oracle.** They earn their place against a complex file
  format. Plain text has none, and `core/tests/properties.rs` covers the two promises that matter.
- **A user guide, translations, a settings file.** They follow from an application's users.
- **The README guard and the rule on commit times.** Those are one person's way of working.
- **Screenshot and virtual-machine scripts.** `doc/ci.md` has the recipes; the scripts were tied to
  grind's windows.

## Consequences

- The repository is half machinery. That is its purpose, and `doc/bootstrap.md` says what goes with a
  shell or a practice somebody drops.
- The same script now lives in two repositories, and a fix in one has to be carried to the other by hand.
