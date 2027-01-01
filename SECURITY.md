<!--
SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>

SPDX-License-Identifier: MIT
-->

# Security

Please report a vulnerability privately, through
[GitHub's form](https://github.com/fwilhe2/editor/security/advisories/new), not in a public issue or pull
request. Say what an attacker has to get someone to open or do, and what happens then.

Only the newest release is fixed.

What this project does on its own: nothing it builds talks to another computer
(`cli/tests/local_only.rs`), every dependency is checked against RustSec on each push and weekly
(`.github/workflows/deny.yml`), and every released file is attested as built from its tag
(`gh attestation verify`).
