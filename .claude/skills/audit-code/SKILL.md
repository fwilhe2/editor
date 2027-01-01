---
name: audit-code
description: Audit the code for decisions made in a shell that belong in the core, then for simplicity, surprise and Rust idiom, and report ranked findings with the fix for each. Use when the user asks to audit, review the architecture, or find duplicated or misplaced logic.
---

<!--
SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>

SPDX-License-Identifier: MIT
-->

# Audit the code

One question comes first: **is this decided in the right place?** A shell draws and forwards events
(`doc/architecture.md`). An audit reports; change code only when the user asked for fixes.

Read first `doc/architecture.md`, `doc/simplicity.md` and the `doc/shells/` file of each shell in
scope, for the differences chosen on purpose.

## 1. Logic in the shells

Ask of each branch, constant and computation in a shell, `cli/` included:

1. Would another client have to give the same answer? Then it is the core's.
2. Could a test check it with no window? Then it can live in the core.
3. Does it exist only because of this toolkit, platform or screen? Then it is the shell's.

```sh
.claude/skills/audit-code/scripts/shared_lines.py      # the same lines in two clients
grep -rnE --include='*.rs' 'app\.(insert|delete|set_|apply)' ui_*/src   # several changes, one undo step?
for d in ui_*/src; do grep -rhoE --include='*.rs' '\b(fn|const) [A-Za-z_0-9]+' $d | sort -u; done |
  sort | uniq -c | awk '$1 >= 3' | sort -rn                # one name in several shells
```

Each hit is a place to read, not a finding. Copies that have drifted apart share no lines and matter
most, because one of them is wrong: read a feature in every client side by side.

## 2. The rest

- The core knows no toolkit, platform or client; what a shell needs is one call that answers it.
- Two ways to do one thing, an option nobody needs, a layer that only passes calls on.
- A name that hides what happens; an error swallowed that the caller had to know.
- States that cannot happen but can be written; `_` over our own enum; `unwrap` on what a file, a user
  or a platform supplies.

## 3. Verify, rank, report

Before reporting, open every place named and try to refute it: is the difference deliberate, does an
issue, `TODO:` or `ponytail:` own it, would the fix leave less to know than before?

Rank: clients that disagree today (give the input and both answers); a decision in a shell; a surprise;
complexity that can be deleted; idiom. Each finding has its `file:line`, the rule, and the fix with what
each shell deletes. One root cause is one finding. Say what was not read. Finding nothing is a result.

When asked to fix: one finding per commit, the core first with a test that needs no window, then every
shell moved to it and its copy deleted in the same piece of work.
