<!--
SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>

SPDX-License-Identifier: MIT
-->

# Simple, not easy

*Simple* is one concept in one place doing one job; *easy* is near at hand. Most accidental complexity
comes from easy steps, and an agent takes easy steps faster than anyone: a decision copied into the
next shell, an option nobody asked for, a module made `pub` so that a test can reach it. File formats
and native toolkits are inherent complexity, and not this document's business.

1. **Done means deleted.** A migration ends with the old path removed.
2. **Decide once, in the core.** When two shells hold the same decision (a key, a constant, a piece of
   geometry, a sentence), it moves into the core.
3. **No optionality without a user.** No cargo feature, setting or flag unless someone named needs the
   other answer.
4. **No `pub` without an outside caller.** A test that needs an internal is a unit test.
5. **Comments and documents describe the present.** How it got there is in `git log`; why an option
   lost is a decision record (`doc/decisions/`).
6. **A new check needs evidence** that it catches what the existing ones cannot.

`cli/tests/simplicity.rs` holds what a test can: no cargo features, and how many functions are long and
how long the longest is, each equal to its ceiling. A long function is split when something else is done
to it; none grows unnoticed. Rule 4 is the compiler's in the core (`unreachable_pub`). The audit-code
skill (`.claude/skills/audit-code/SKILL.md`) looks for the rest.

Every new feature answers two questions: who needs it, and what replaces it if it goes.
