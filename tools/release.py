#!/usr/bin/env python3
"""Versions and what they bring, all from CHANGELOG.md.

    tools/release.py 0.2.0       makes a version of what is under "Unreleased", everywhere it is named
    tools/release.py --version   the newest version
    tools/release.py --notes     what it brings, as the text of its release
"""

import datetime
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
LOG = ROOT / "CHANGELOG.md"
CARGO = ROOT / "Cargo.toml"
OPEN = "## Unreleased\n"
HEAD = re.compile(r"^## (\d+\.\d+\.\d+) - \d{4}-\d\d-\d\d\n", re.M)
NAMED = re.compile(r'^version = "(.*)"$', re.M)


def newest() -> tuple[str, str]:
    """The newest version, and what stands below it."""
    log = LOG.read_text()
    heads = list(HEAD.finditer(log))
    if not heads:
        sys.exit("CHANGELOG.md names no version")
    end = heads[1].start() if len(heads) > 1 else len(log)
    return heads[0][1], log[heads[0].end() : end].strip()


def number(version: str) -> tuple[int, ...]:
    return tuple(int(n) for n in version.split("."))


def make(version: str) -> None:
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        sys.exit(f"{version} is no version: it takes three numbers, as in 0.2.0")
    if number(version) <= number(newest()[0]):
        sys.exit(f"{version} is not newer than {newest()[0]}")
    log = LOG.read_text()
    if OPEN not in log:
        sys.exit('CHANGELOG.md has no "## Unreleased"')
    before, after = log.split(OPEN, 1)
    if not after[: HEAD.search(after).start()].strip():
        sys.exit('there is nothing under "Unreleased" yet')
    LOG.write_text(f"{before}{OPEN}\n## {version} - {datetime.date.today()}\n{after}")
    CARGO.write_text(NAMED.sub(f'version = "{version}"', CARGO.read_text(), count=1))
    subprocess.run(["cargo", "update", "--workspace", "--offline", "--quiet"], cwd=ROOT, check=True)
    print(f"Now commit this as {version}, push it, and start:\n  gh workflow run android.yml")


def main() -> None:
    match sys.argv[1:]:
        case ["--version"]:
            version = newest()[0]
            named = NAMED.search(CARGO.read_text())[1]
            if named != version:
                sys.exit(f"Cargo.toml says {named}, CHANGELOG.md {version}: use tools/release.py to make a version")
            print(version)
        case ["--notes"]:
            print(newest()[1])
        case [version] if not version.startswith("-"):
            make(version)
        case _:
            sys.exit(__doc__)


main()
