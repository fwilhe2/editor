<!--
SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>

SPDX-License-Identifier: MIT
-->

# Issues

What is to be done, one Markdown file per issue, so that an agent and a person read and change them
with the code. `/new-issue` writes one, `/tidy-issues` holds them all against the code, and
`/suggest-task` picks what to do next (`.claude/skills/`; any agent can follow them).

- **The commit that does the work ticks its boxes, and the one that finishes an issue deletes its
  file.** Git keeps the history.
- Before calling work done, hold the issue's *To do* against the diff and say which boxes are open.
- An issue is a proposal, not a decision: question it before building it.

```markdown
# What will be true when it is done

## Problem
What is wrong or missing today, with a file for every claim.

## Proposal
What to build, and each decision it needs, named as one.

## To do
- [ ] Steps in the order they land: decisions, the core, the CLI, the shells, docs and tests.

## Caveats
What could go wrong, what is out of scope, what was decided against.
```
