<!--
SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>

SPDX-License-Identifier: MIT
-->

# Contributing

[`AGENTS.md`](AGENTS.md) is for people too: what is where, the rules a test checks, and the ones that
matter as much. [`doc/tour.md`](doc/tour.md) is the way in.

1. Look in [`issues/`](issues/README.md), where the to-do list lives, one file each.
2. Change the core first, then the CLI, then the shells
   ([`doc/architecture.md`](doc/architecture.md), "Checklists").
3. If someone using it would notice, add a line to [`CHANGELOG.md`](CHANGELOG.md).
4. Run `scripts/check.sh`. It says what it could not run on your machine; CI runs the rest.

**Written with an agent?** Fine, and you answer for it as if you had typed it: you have read it, run it,
and looked at it if it draws something.

**Licence.** Contributions are under this repository's licence, and every new file says so in its header
(`reuse annotate --copyright "Your Name <address>" --license MIT path`). Code from elsewhere keeps its
own header and goes on the list of [`doc/third-party.md`](doc/third-party.md).
