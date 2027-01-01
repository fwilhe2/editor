---
name: prepare-release
description: Get main ready for the next release before Actions → Release runs. Rewrites CHANGELOG.md's Unreleased section, reviews issues/, checks dependencies for advisories, looks for half-built features and false claims, and reports a ranked list. Use when the user says prepare, check or get ready for a release.
---

<!--
SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>

SPDX-License-Identifier: MIT
-->

# Prepare a release

`doc/releasing.md` is the release itself; it publishes `## Unreleased` as it stands. This makes main
worth releasing first. Fix what is mechanical, and leave decisions to the user.

1. **Where things stand**: `git status -sb`; `git tag --list 'v*' --sort=-v:refname | head -1` and the
   commits since; `gh run list --branch main --limit 10`; whether a dry run of `release.yml` passed
   since a workflow it calls last changed.
2. **Rewrite `## Unreleased`**, holding it against the commits since the tag:
   - one entry per change somebody notices, in their words: no crate, path or function names;
   - what one feature grew commit by commit is one entry; a fix to something new in this release is
     none;
   - under the heading `doc/releasing.md` §1 asks for, since it decides the version;
   - a missing entry is written, a false one corrected against the code.

   Then `scripts/release-notes.py next` says the version and what decided it. Show the user both.
3. **Issues**: a box ticked or an issue deleted since the tag has its entry; an open box on something
   already reachable is finished, hidden or said in the notes.
4. **Dependencies**: the audit-pins skill; the latest `deny.yml` run; open Dependabot pull requests. An
   advisory in a shipped crate with a fix is a blocker (`cargo tree -i <crate> -e normal --target all`
   says whether it ships).
5. **Half-built features**: `grep -rnE 'todo!\(|unimplemented!\(|TODO:'`; the *Named gaps* in
   `doc/shells/`; a menu item that does nothing.
6. **Everything green here**: `scripts/check.sh`, naming what it skipped, and every GUI shell looked at
   that changed since the tag.

**Report** the version first, then one ranked list: blockers, should do, can wait. Each with where it is
and the fix in a sentence. Ask which to do, and do not start the release yourself.
