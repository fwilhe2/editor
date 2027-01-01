---
name: suggest-task
description: Survey issues/ and suggest what to work on next, sized to the time and attention the user has, each with its next concrete step and what it needs from them. Read-only. Use when the user asks what to do next, for a quick win, or for something bigger.
---

<!--
SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>

SPDX-License-Identifier: MIT
-->

# Suggest a task

Read `issues/` and propose a few tasks; the user picks. Change nothing.

**An issue is a proposal, not a decision.** One that is undecided or too large has a scoping
conversation as its next step, and that can end with the issue deleted.

1. **What the user has.** Read the request for a size ("quick", "a big one", "while I'm away", which
   means work that needs no decision on the way). If nothing is said, suggest one of each size.
2. **Read every issue** and note: how near it is to closing; the first open box that can be done now
   (a large issue often has a small first step); whether it is decided; what it needs from the user
   (nothing, a decision, a look at a real Mac or Windows screen, an account); what blocks it.
   - **S**: one crate, no shell. **M**: the core and the CLI, or one shell. **L**: every shell.
   - Outside `issues/`: a red check on main, a Dependabot pull request that is stuck, `TODO:` comments.
3. **Rank** by what finishes an issue or unblocks another, then what needs nothing from the user, then
   what someone using the application would notice.
4. **Suggest** at most three, a few lines each: the task and the slice, its size and why, what it needs
   from the user, and the commit it ends with. Then what to scope first, and what is waiting on what.
