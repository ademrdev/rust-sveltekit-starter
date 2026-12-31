#!/usr/bin/env python3
"""Documentation checks: frontmatter, links, index, shims, line budgets.

Stdlib only. Run from anywhere; paths resolve from the repository root
(the parent of this script's directory). Exit 1 with every violation
listed, exit 0 when clean. See docs/decisions/0014 for the standard.
"""

from __future__ import annotations

import re
import sys
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"

REQUIRED_FIELDS = ("title", "kind", "status", "created", "updated")
KINDS = {
    "adr", "spec", "plan", "tasks", "guide", "reference",
    "runbook", "research", "state",
}
STATUSES = {
    "draft", "proposed", "accepted", "implemented", "current",
    "deprecated", "superseded", "rejected",
}
# The index is llms-style (H1 first, no frontmatter); templates carry a
# frontmatter skeleton for copying, so they are exempt from both the
# frontmatter and link checks.
FRONTMATTER_EXEMPT = {"docs/README.md"}
LINK_EXEMPT_PREFIXES = ("docs/templates/",)

SHIMS = ("GEMINI.md", ".github/muse-instructions.md", ".cursor/rules/agents.mdc")
SHIM_MAX_LINES = 20
LINE_BUDGETS = {
    "AGENTS.md": 180,
    "crates/AGENTS.md": 80,
    "web/AGENTS.md": 80,
    "docs/state/current.md": 100,
}
# Words that would mean a shim has started duplicating rules.
SHIM_FORBIDDEN = ("unwrap", "clippy", "migrate", "hexagonal", "yagni", "kiss")

LINK_RE = re.compile(r"\[[^\]]*\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)")
FENCE_RE = re.compile(r"^```.*?^```", re.MULTILINE | re.DOTALL)


def rel(path: Path) -> str:
    return path.relative_to(ROOT).as_posix()


def parse_frontmatter(text: str) -> dict[str, str] | None:
    if not text.startswith("---\n"):
        return None
    end = text.find("\n---", 4)
    if end == -1:
        return None
    fields: dict[str, str] = {}
    for line in text[4:end].splitlines():
        if ":" in line and not line.startswith((" ", "\t", "-")):
            key, _, value = line.partition(":")
            fields[key.strip()] = value.strip().strip("\"'")
    return fields


def check_frontmatter(path: Path, text: str, errors: list[str]) -> None:
    name = rel(path)
    if name in FRONTMATTER_EXEMPT or name.startswith("docs/templates/"):
        return
    fields = parse_frontmatter(text)
    if fields is None:
        errors.append(f"{name}: missing frontmatter block")
        return
    for field in REQUIRED_FIELDS:
        if not fields.get(field):
            errors.append(f"{name}: frontmatter missing '{field}'")
    if fields.get("kind") and fields["kind"] not in KINDS:
        errors.append(f"{name}: unknown kind '{fields['kind']}' (allowed: {sorted(KINDS)})")
    if fields.get("status") and fields["status"] not in STATUSES:
        errors.append(f"{name}: unknown status '{fields['status']}' (allowed: {sorted(STATUSES)})")
    for field in ("created", "updated"):
        value = fields.get(field, "")
        if value:
            try:
                date.fromisoformat(value)
            except ValueError:
                errors.append(f"{name}: frontmatter '{field}' is not YYYY-MM-DD: {value!r}")


def check_links(path: Path, text: str, errors: list[str]) -> None:
    name = rel(path)
    if name.startswith(LINK_EXEMPT_PREFIXES):
        return
    body = FENCE_RE.sub("", text)
    for target in LINK_RE.findall(body):
        if target.startswith(("http://", "https://", "mailto:", "#")):
            continue
        target_path = target.split("#", 1)[0]
        if not target_path:
            continue
        resolved = (path.parent / target_path).resolve()
        if not resolved.exists():
            errors.append(f"{name}: broken link -> {target}")


def main() -> int:
    errors: list[str] = []
    if not DOCS.is_dir():
        print("check-docs: docs/ directory missing")
        return 1

    doc_files = sorted(DOCS.rglob("*.md"))
    for path in doc_files:
        text = path.read_text(encoding="utf-8")
        check_frontmatter(path, text, errors)
        check_links(path, text, errors)

    # Index completeness: every doc except the index itself is linked
    # from docs/README.md, and every index link exists (link check).
    index = DOCS / "README.md"
    if not index.exists():
        errors.append("docs/README.md: index missing")
    else:
        index_text = index.read_text(encoding="utf-8")
        linked = {
            (DOCS / t.split("#", 1)[0]).resolve()
            for t in LINK_RE.findall(FENCE_RE.sub("", index_text))
            if not t.startswith(("http://", "https://", "mailto:", "#"))
        }
        for path in doc_files:
            if path == index:
                continue
            if path.resolve() not in linked:
                errors.append(f"docs/README.md: {rel(path)} is not listed in the index")

    # Root-level docs that carry links into docs/.
    for extra in ("README.md", "AGENTS.md", "crates/AGENTS.md", "web/AGENTS.md"):
        path = ROOT / extra
        if path.exists():
            check_links(path, path.read_text(encoding="utf-8"), errors)
        else:
            errors.append(f"{extra}: missing")

    # Shim sync: thin pointers to AGENTS.md, no duplicated rules.
    for shim in SHIMS:
        path = ROOT / shim
        if not path.exists():
            errors.append(f"{shim}: vendor shim missing")
            continue
        text = path.read_text(encoding="utf-8")
        if "AGENTS.md" not in text:
            errors.append(f"{shim}: shim does not reference AGENTS.md")
        lines = len(text.splitlines())
        if lines > SHIM_MAX_LINES:
            errors.append(f"{shim}: shim is {lines} lines (max {SHIM_MAX_LINES}); rules belong in AGENTS.md")
        lowered = text.lower()
        for word in SHIM_FORBIDDEN:
            if word in lowered:
                errors.append(f"{shim}: shim mentions '{word}'; duplicated rules belong in AGENTS.md")

    # Line budgets keep always-read files token-cheap.
    for name, budget in LINE_BUDGETS.items():
        path = ROOT / name
        if not path.exists():
            errors.append(f"{name}: missing")
            continue
        lines = len(path.read_text(encoding="utf-8").splitlines())
        if lines > budget:
            errors.append(f"{name}: {lines} lines exceeds budget of {budget}")

    if errors:
        print(f"check-docs: {len(errors)} violation(s)")
        for error in errors:
            print(f"  - {error}")
        return 1
    print(f"check-docs: ok ({len(doc_files)} docs, index complete, shims in sync)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
