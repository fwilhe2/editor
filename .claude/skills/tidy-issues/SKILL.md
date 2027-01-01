---
name: tidy-issues
description: Clean up issues/. Checks every open box against the code, git history and CI, ticks what is done, drops what no longer applies, deletes finished issues, and asks only for decisions the repository cannot answer. Use when the user asks to clean up, tidy, prune or go through the issues, or which are done or still relevant.
---

<!--
SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>

SPDX-License-Identifier: MIT
-->

# Tidy the issues

Work lands without its box being ticked, and boxes outlive their reasons. This brings `issues/` back
in line with the repository. Settle yourself what the repository can answer; ask only for a judgement
or a fact it does not hold. Implementing is out of scope: an open, relevant box stays open.

1. **Each open box**, from evidence (`git log -S'<identifier>'`, `grep -rn`, `gh run list`, running
   the one test it names):
   - *Done*: tick it, naming the commit, path or number. Partly done: say so and leave it open.
   - *No longer applies*: delete it, with the reason in the commit message.
   - *Due* (a review with a date): gather what it asks about before asking the user.
   - *Open*: leave it, with any stale fact in it corrected.
2. **The issue's facts**: every path, test and section it cites exists, and its *Problem* is still
   true.
3. **The issue as a whole**: every box ticked, or the problem gone: delete the file and every
   reference to it (`grep -rn 'issues/<slug>'`). Two covering the same ground: merge them.
4. **Ask once**, every remaining question in one batch, each standing on its own with its evidence and
   a recommendation.
5. **Commit** one issue at a time, paths staged explicitly, if the user has asked for commits. Report a
   table: ticked, dropped, deleted, unchanged.
