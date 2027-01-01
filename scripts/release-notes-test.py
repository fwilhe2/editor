#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>
#
# SPDX-License-Identifier: MIT
#
# scripts/release-notes-test.py — `release-notes.py next`, run in a repository made for each case.

import pathlib
import shutil
import subprocess
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parent / "release-notes.py"
BREAKING = "### Breaking changes\n\n- A verb is gone.\n  Use the other.\n\n"
CHANGES = "### Changes\n\n- A new verb.\n\n"
FIXES = "### Fixes\n\n- A crash.\n\n"
EMPTY = "### Breaking changes\n\n### Changes\n\n### Fixes\n\n"
RELEASED = "## 0.0.1 — 2026-01-01\n\n### Breaking changes\n\n- An old break.\n"


class Next(unittest.TestCase):
    def run_next(self, unreleased: str, tags: list[str], main: str) -> subprocess.CompletedProcess:
        with tempfile.TemporaryDirectory() as root:
            repo = pathlib.Path(root)

            def git(*args: str) -> None:
                who = ["-c", "user.name=t", "-c", "user.email=t@example.org"]
                off = ["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"]
                subprocess.run(["git", *who, *off, *args], cwd=repo, check=True)

            (repo / "scripts").mkdir()
            shutil.copy(SCRIPT, repo / "scripts")
            (repo / "Cargo.toml").write_text(f'[workspace.package]\nversion = "{main}"\n')
            (repo / "CHANGELOG.md").write_text(f"# Notes\n\n## Unreleased\n\n{unreleased}{RELEASED}")
            git("init", "-q")
            git("remote", "add", "origin", ".")
            git("commit", "-q", "--allow-empty", "-m", "x")
            for tag in tags:
                git("tag", "-a", tag, "-m", tag)
            return subprocess.run(
                ["python3", repo / "scripts/release-notes.py", "next"], capture_output=True, text=True
            )

    def check(self, unreleased: str, tags: list[str], main: str, version: str, *why: str) -> None:
        done = self.run_next(unreleased, tags, main)
        self.assertEqual((done.returncode, done.stdout), (0, version + "\n"), done.stderr)
        for part in why:
            self.assertIn(part, done.stderr)
        self.assertNotIn("An old break", done.stderr)

    def test_each_heading_from_1_0(self):
        tags = ["v1.2.3"]
        self.check(BREAKING + CHANGES + FIXES, tags, "1.2.4-dev", "2.0.0", "A verb is gone.\n  Use the other.")
        self.check(EMPTY.replace("### Changes\n\n", CHANGES), tags, "1.2.4-dev", "1.3.0", "A new verb.")
        self.check(FIXES, tags, "1.2.4-dev", "1.2.4", "A crash.")

    def test_each_heading_before_1_0(self):
        tags = ["v0.9.1"]
        self.check(BREAKING + CHANGES + FIXES, tags, "0.9.2-dev", "0.10.0", "A verb is gone.", "before 1.0")
        self.check(CHANGES + FIXES, tags, "0.9.2-dev", "0.9.2", "A new verb.")
        self.check(FIXES, tags, "0.9.2-dev", "0.9.2", "A crash.")

    def test_an_empty_section_is_a_patch(self):
        self.check(EMPTY, ["v1.2.3"], "1.2.4-dev", "1.2.4", "nothing under Unreleased")

    def test_mains_version_is_a_floor(self):
        self.check(FIXES, ["v0.9.1"], "1.0.0-dev", "1.0.0", "A crash.", "Main's own version is higher")
        self.check(BREAKING, ["v1.2.3"], "1.4.0-dev", "2.0.0")

    def test_no_tag_releases_mains_version(self):
        self.check(BREAKING, [], "0.1.0-dev", "0.1.0", "first release")

    def test_the_latest_tag_is_the_highest_release(self):
        self.check(FIXES, ["v0.10.0", "v0.9.9", "v0.11.0-rc1", "nightly"], "0.10.1-dev", "0.10.1")

    def test_a_line_under_another_heading_is_refused(self):
        for unreleased in ["### Breaking Changes\n\n- A slip.\n\n", "- A slip.\n\n"]:
            done = self.run_next(unreleased, ["v1.2.3"], "1.2.4-dev")
            self.assertEqual((done.returncode, done.stdout), (1, ""))
            self.assertIn("A slip.", done.stderr)


class Cut(unittest.TestCase):
    def test_the_section_is_published_and_kept_and_a_fresh_one_opened(self):
        with tempfile.TemporaryDirectory() as root:
            repo = pathlib.Path(root)
            (repo / "scripts").mkdir()
            shutil.copy(SCRIPT, repo / "scripts")
            changelog = repo / "CHANGELOG.md"
            changelog.write_text(f"# Notes\n\n## Unreleased\n\n{EMPTY.replace(CHANGES[:13], CHANGES)}{RELEASED}")

            def run(*args: str) -> None:
                subprocess.run(["python3", repo / "scripts/release-notes.py", *args], check=True)

            run("cut", "0.1.0", str(repo / "notes.md"), "someone/app")
            notes = (repo / "notes.md").read_text()
            self.assertIn("https://github.com/someone/app/releases/download/v0.1.0/", notes)
            self.assertIn("## What changed\n\n#### Changes\n\n- A new verb.", notes)
            self.assertNotIn("Breaking", notes, "a heading with nothing under it")
            self.assertRegex(changelog.read_text(), r"## 0\.1\.0 — \d{4}-\d\d-\d\d\n\n### Changes\n\n- A new verb.")
            run("open")
            run("open")
            self.assertEqual(changelog.read_text().count("## Unreleased\n\n### Breaking changes"), 1)


if __name__ == "__main__":
    unittest.main()
