#!/usr/bin/env python3
"""Bump the workspace version and keep manifests, docs, and CHANGELOG in sync."""

from __future__ import annotations

import argparse
import datetime as dt
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SEMVER = re.compile(r"^[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?$")
INTERNAL_DEP = re.compile(
    r'(?m)^(tencent-cloud(?:-[a-z0-9-]+)?) = \{ version = "([^"]+)", path = ',
)

DOC_GLOBS = (
    "README.md",
    "src/lib.rs",
    "sdk/*/README.md",
    "sdk/common/README.md",
    "sdk/common/src/lib.rs",
)


def die(message: str) -> None:
    print(f"error: {message}", file=sys.stderr)
    raise SystemExit(1)


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def write(path: Path, content: str, dry_run: bool) -> None:
    if dry_run:
        print(f"would update {path.relative_to(ROOT)}")
        return
    path.write_text(content, encoding="utf-8")
    print(f"updated {path.relative_to(ROOT)}")


def current_version(cargo_toml: str) -> str:
    match = re.search(
        r"(?ms)^\[workspace\.package\]\n(?:.*\n)*?version = \"([^\"]+)\"",
        cargo_toml,
    )
    if not match:
        die("Cargo.toml is missing [workspace.package] version")
    return match.group(1)


def bump_cargo_toml(content: str, old: str, new: str) -> str:
    updated, count = re.subn(
        rf'(?m)^version = "{re.escape(old)}"$',
        f'version = "{new}"',
        content,
        count=1,
    )
    if count != 1:
        die("failed to update [workspace.package] version")

    def replace_dep(match: re.Match[str]) -> str:
        name, version = match.group(1), match.group(2)
        if version != old:
            die(f"{name} version is {version}, expected {old}")
        return f'{name} = {{ version = "{new}", path = '

    updated, dep_count = INTERNAL_DEP.subn(replace_dep, updated)
    if dep_count == 0:
        die("no internal tencent-cloud-* workspace dependencies found")
    return updated


def bump_docs(old: str, new: str, dry_run: bool) -> None:
    seen: set[Path] = set()
    for pattern in DOC_GLOBS:
        for path in ROOT.glob(pattern):
            if path in seen or not path.is_file():
                continue
            seen.add(path)
            content = read(path)
            if old not in content:
                continue
            write(path, content.replace(old, new), dry_run)


def bump_changelog(old: str, new: str, dry_run: bool) -> None:
    path = ROOT / "CHANGELOG.md"
    content = read(path)
    if "## [Unreleased]" not in content:
        die("CHANGELOG.md is missing ## [Unreleased]")
    if f"## [{new}]" in content:
        die(f"CHANGELOG.md already has ## [{new}]")

    today = dt.date.today().isoformat()
    updated = content.replace(
        "## [Unreleased]",
        f"## [Unreleased]\n\n## [{new}] - {today}",
        1,
    )
    updated = updated.replace(
        f"当前工作区版本号仍标记为 `{old}`",
        f"当前工作区版本为 `{new}`",
    )
    updated = updated.replace(
        f"当前工作区版本为 `{old}`",
        f"当前工作区版本为 `{new}`",
    )
    updated = re.sub(
        r"\s*下一版发布不得覆盖 `[^`]+`，应使用新的版本号。",
        "",
        updated,
        count=1,
    )
    write(path, updated, dry_run)


def refresh_lockfile(dry_run: bool) -> None:
    if dry_run:
        print("would run cargo update --workspace")
        return
    subprocess.run(
        ["cargo", "update", "--workspace"],
        cwd=ROOT,
        check=True,
    )
    print("updated Cargo.lock")


def leftover_versions(old: str) -> list[str]:
    leftovers: list[str] = []
    files = [ROOT / "Cargo.toml", ROOT / "Cargo.lock"]
    for pattern in DOC_GLOBS:
        files.extend(ROOT.glob(pattern))
    for path in files:
        if not path.is_file():
            continue
        text = read(path)
        if path.name == "Cargo.lock":
            if re.search(
                rf'(?m)^name = "tencent-cloud(?:-[a-z0-9-]+)?"\nversion = "{re.escape(old)}"$',
                text,
            ):
                leftovers.append(str(path.relative_to(ROOT)))
            continue
        if old in text:
            leftovers.append(str(path.relative_to(ROOT)))
    return leftovers


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Bump the workspace version and sync manifests, docs, and CHANGELOG.",
    )
    parser.add_argument("version", help="new version, for example 0.2.0")
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="print planned updates without writing files",
    )
    return parser.parse_args()


def main() -> None:
    args = parse_args()
    new = args.version
    if not SEMVER.match(new):
        die(f"invalid version: {new}")

    cargo_path = ROOT / "Cargo.toml"
    cargo_toml = read(cargo_path)
    old = current_version(cargo_toml)
    if old == new:
        die(f"workspace is already at {new}")

    print(f"bump {old} -> {new}")
    write(cargo_path, bump_cargo_toml(cargo_toml, old, new), args.dry_run)
    bump_docs(old, new, args.dry_run)
    bump_changelog(old, new, args.dry_run)
    refresh_lockfile(args.dry_run)

    if args.dry_run:
        return

    leftovers = leftover_versions(old)
    if leftovers:
        die("old version remains in: " + ", ".join(leftovers))
    print("done")


if __name__ == "__main__":
    main()
