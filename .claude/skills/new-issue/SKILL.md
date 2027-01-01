---
name: new-issue
description: Create a new issue as a Markdown file in issues/. Interviews the user about what they want, challenges it against the code and the rules, then writes issues/<slug>.md. Use when the user asks to file, open, create or write up an issue, a ticket, or "something to do later".
---

<!--
SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>

SPDX-License-Identifier: MIT
-->

# Create a new issue

Issues are files in `issues/`, deleted by the commit that finishes them (`issues/README.md`).

## 1. Ask what they want

If the request already says it, restate it in one sentence and go on. Otherwise ask, at most three
questions a round, and stop once the answers would not change the issue:

- What is wrong or missing, as someone using the application would notice it?
- Which front-ends does it touch?
- What would done look like?

## 2. Look before writing

- `ls issues/`: is there one already? Then offer to update it.
- The code and `doc/` for the area: what exists, what is half-built, what `doc/decisions/` ruled out.
- `grep -rn 'TODO:\|ponytail:'` near the code: a known ceiling is often the issue already.

## 3. Challenge it

Say plainly where the request runs into something, with the reason:

- **Is it already there**, partly, under another name, or reachable another way?
- **Does it break a rule** of `doc/architecture.md` or `doc/simplicity.md`?
- **Is it larger than it sounds?** A capability is the core, the CLI, the sample script and every
  shell. Say which of these it needs.
- **Is the stated fix the real problem?** Ask what they were doing when they hit it.
- **One issue or two?** Split anything with independent parts.

Agree on the scope, summarise it in a few lines, and get a go-ahead before writing the file.

## 4. Write it

`issues/<slug>.md` in the shape `issues/README.md` gives, every claim with its file. Show the path
and ask whether to commit it, that file alone.
