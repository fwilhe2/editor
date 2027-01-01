#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Florian Wilhelm <fwilhelm.wgt+github@gmail.com>
#
# SPDX-License-Identifier: MIT
#
# release-notes.py — CHANGELOG.md's `## Unreleased` section, at a release (.github/workflows/release.yml):
#
#   scripts/release-notes.py next
#       # the version the section makes of the latest release tag on `origin`, on stdout; what
#       # decided it, as Markdown, on stderr. The rule is doc/releasing.md's
#   scripts/release-notes.py cut 1.2.0 notes.md owner/repo
#       # the release page's notes to notes.md: where to download, then the section with empty
#       # headings dropped; in CHANGELOG.md the section's heading becomes `## 1.2.0 — <date>`
#   scripts/release-notes.py files 1.2.0          # the files those notes link, one a line
#   scripts/release-notes.py open                 # a fresh, empty `## Unreleased` on top

import datetime
import pathlib
import re
import subprocess
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
CHANGELOG = ROOT / "CHANGELOG.md"
UNRELEASED = "## Unreleased"
BREAKING, CHANGES, FIXES = "### Breaking changes", "### Changes", "### Fixes"
TEMPLATE = [UNRELEASED, "", BREAKING, "", CHANGES, "", FIXES, ""]

Version = tuple[int, int, int]


def section(lines: list[str]) -> tuple[int, int]:
    """The Unreleased section's heading line and the line after its last."""
    start = lines.index(UNRELEASED)
    end = next(
        (i for i in range(start + 1, len(lines)) if lines[i].startswith("## ")), len(lines)
    )
    return start, end


def notes(body: list[str]) -> str:
    """The body with every heading that has nothing under it left out."""
    out: list[str] = []
    pending: list[str] = []
    for line in body:
        if line.startswith("### "):
            pending = ([""] if out else []) + [line, ""]
        elif line.strip():
            out += pending
            pending = []
            out.append(line)
    text = "\n".join(out).strip()
    return (text or "No changes a user would notice.") + "\n"


def dotted(version: Version) -> str:
    return ".".join(map(str, version))


def entries(body: list[str]) -> dict[str, list[str]]:
    """The lines under each heading. One outside the three would decide nothing: refused."""
    under: dict[str, list[str]] = {BREAKING: [], CHANGES: [], FIXES: []}
    heading = "no heading"
    for line in filter(str.strip, body):
        if line.startswith("### "):
            heading = line
        elif heading in under:
            under[heading].append(line)
        else:
            sys.exit(f"CHANGELOG.md: under {heading}, not one of {', '.join(under)}: {line}")
    return under


def decide(body: list[str], latest: Version | None, main: Version) -> tuple[Version, str]:
    """The next release's version, and what decided it."""
    under = entries(body)
    if latest is None:
        return main, "The first release: the version main carries."
    major, minor, patch = latest
    heading = next((h for h, lines in under.items() if lines), None)
    if heading == BREAKING:
        kind, version = ("major", (major + 1, 0, 0)) if major else ("minor", (0, minor + 1, 0))
    elif heading == CHANGES and major:
        kind, version = "minor", (major, minor + 1, 0)
    else:
        kind, version = "patch", (major, minor, patch + 1)
    before = "" if major else ", before 1.0"
    why = f"A {kind} release after {dotted(latest)}{before}: {dotted(version)}, "
    if heading:
        why += f"decided by *{heading.removeprefix('### ')}*:\n\n" + "\n".join(under[heading])
    else:
        why += "with nothing under Unreleased."
    if main > version:
        version = main
        why += f"\n\nMain's own version is higher, so the release is {dotted(main)}."
    return version, why


def next_() -> None:
    # Asked of the remote: a CI checkout has no tags, and a clone's may be old.
    refs = subprocess.run(
        ["git", "ls-remote", "--tags", "--refs", "origin"],
        cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True,
    ).stdout
    tags = re.findall(r"\trefs/tags/v(\d+)\.(\d+)\.(\d+)$", refs, re.MULTILINE)
    latest = max((tuple(map(int, tag)) for tag in tags), default=None)
    carried = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"]
    main = tuple(map(int, carried.split("-")[0].split(".")))
    lines = CHANGELOG.read_text().splitlines()
    start, end = section(lines)
    version, why = decide(lines[start + 1 : end], latest, main)
    print(f"## The next release: {dotted(version)}\n\n{why}\n", file=sys.stderr)
    print(dotted(version))


def downloads(version: str, repo: str) -> str:
    """Which file to download on each platform, linked; the names are release.yml's."""
    base = f"https://github.com/{repo}/releases/download/v{version}"

    def link(label: str, name: str) -> str:
        return f"[{label}]({base}/{name})"

    def package(label: str, name: str) -> str:
        deb, rpm = f"{name}_{version}-1_amd64.deb", f"{name}-{version}-1.x86_64.rpm"
        return f"| {label} | {link(deb, deb)} | {link(rpm, rpm)} |"

    packages = "\n".join(
        package(label, name)
        for label, name in [
            ("Window", "quill-gtk"),
            ("Terminal", "quill-tui"),
            ("Command line", "quill"),
        ]
    )
    dmg, exe = f"Quill-{version}.dmg", f"quill-win32-{version}-x86_64.exe"
    web = f"quill-web-{version}.zip"

    return f"""## Download

**Linux**, x86_64: one package per program.

| | Debian, Ubuntu | Fedora |
|---|---|---|
{packages}

**macOS**, Apple silicon and Intel: {link(dmg, dmg)}. It is not notarized, so macOS refuses it the first time: open System Settings ▸ Privacy & Security and choose *Open Anyway*.

**Windows**, x64: {link(exe, exe)}, nothing to install. It is not signed, so SmartScreen asks first: *More info* ▸ *Run anyway*.

**In the browser**: {link(web, web)}, static files for any web server.

Every file is attested as built from this tag: `gh attestation verify <file> -R {repo}`.

"""


def files(version: str) -> None:
    """The files the notes link, for release.yml to hold against what was built."""
    print("\n".join(re.findall(r"/releases/download/v[^/)]+/([^)]+)\)", downloads(version, "o/r"))))


def demote(text: str) -> str:
    """Headings one level down, under the release page's own `## What changed`."""
    return "\n".join("#" + line if line.startswith("### ") else line for line in text.splitlines()) + "\n"


def cut(version: str, out: pathlib.Path, repo: str) -> None:
    lines = CHANGELOG.read_text().splitlines()
    start, end = section(lines)
    out.write_text(downloads(version, repo) + "## What changed\n\n" + demote(notes(lines[start + 1 : end])))
    # The release's notes as published, empty headings and all removed.
    released = notes(lines[start + 1 : end]).rstrip("\n").splitlines()
    lines[start:end] = [f"## {version} — {datetime.date.today().isoformat()}", "", *released, ""]
    CHANGELOG.write_text("\n".join(lines) + "\n")


def open_() -> None:
    lines = CHANGELOG.read_text().splitlines()
    if UNRELEASED in lines:
        return
    first = next(i for i, line in enumerate(lines) if line.startswith("## "))
    lines[first:first] = TEMPLATE
    CHANGELOG.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    match sys.argv[1:]:
        case ["next"]:
            next_()
        case ["cut", version, out, repo]:
            cut(version, pathlib.Path(out), repo)
        case ["files", version]:
            files(version)
        case ["open"]:
            open_()
        case _:
            sys.exit("usage: release-notes.py next | cut <version> <out> <owner/repo> | files <version> | open")
