"""Checks skill frontmatter and relative links in the repo's Markdown."""

import json
import re
import sys
from pathlib import Path

root = Path(__file__).resolve().parent.parent
errors = []

for skill in sorted(root.glob("skills/*/SKILL.md")):
    text = skill.read_text()
    match = re.match(r"---\n(.*?)\n---\n", text, re.S)
    if not match:
        errors.append(f"{skill.relative_to(root)}: no frontmatter")
        continue
    fields = dict(
        line.split(":", 1) for line in match.group(1).splitlines() if ":" in line
    )
    for key, value in fields.items():
        value = value.strip()
        if (
            re.search(r"(:\s|\s#)", value)
            or value.endswith(":")
            or re.match(r"[\[\]{}>|*&!%@`#'\"]|[-?:]( |$)", value)
        ) and not re.fullmatch(r"'(?:[^']|'')*'|\"(?:[^\"\\]|\\.)*\"", value):
            errors.append(
                f"{skill.relative_to(root)}: {key} is a plain YAML value that parses wrongly (': ', ' #', a trailing ':' or a leading indicator); reword it or quote it"
            )
    name = fields.get("name", "").strip()
    if name != skill.parent.name:
        errors.append(f"{skill.relative_to(root)}: name '{name}' doesn't match its folder")
    description = fields.get("description", "").strip()
    if not description:
        errors.append(f"{skill.relative_to(root)}: no description")
    else:
        # The skills CLI shows only the first 57 characters as a hint, and the full text in a panel.
        first = re.split(r"\.(?:\s|$)", description, maxsplit=1)[0]
        if len(first) > 57:
            errors.append(
                f"{skill.relative_to(root)}: description is {len(first)} characters before its first full stop, over 57"
            )
        if len(description) > 1024:
            errors.append(f"{skill.relative_to(root)}: description is {len(description)} characters, over 1024")

PLATFORMS = ("linux-x64", "linux-arm64", "macos-arm64", "macos-x64")
pins = root / "skills/brain/brain.json"
brain_skill = root / "skills/brain/SKILL.md"
if brain_skill.exists() and not pins.exists():
    errors.append("skills/brain/brain.json: missing")
if pins.exists():
    name = "skills/brain/brain.json"
    data, parsed = None, False
    try:
        data, parsed = json.loads(pins.read_text()), True
    except json.JSONDecodeError as e:
        errors.append(f"{name}: {e}")
    if parsed and not isinstance(data, dict):
        errors.append(f"{name}: must be a JSON object")
    elif isinstance(data, dict):
        version = data.get("version")
        if not isinstance(version, str) or not re.fullmatch(r"\d+\.\d+\.\d+", version):
            errors.append(f"{name}: version must be X.Y.Z")
        if data.get("tag") != f"brain-v{version}":
            errors.append(f"{name}: tag must be brain-v{version}")
        if not re.fullmatch(r"[\w.-]+/[\w.-]+", str(data.get("repo", ""))):
            errors.append(f"{name}: repo must be owner/name")
        platforms = data.get("platforms")
        if not isinstance(platforms, dict) or set(platforms) != set(PLATFORMS):
            errors.append(f"{name}: platforms must be exactly {', '.join(PLATFORMS)}")
            platforms = {}
        sizes = []
        for platform, pin in platforms.items():
            pin = pin if isinstance(pin, dict) else {}
            if not isinstance(pin.get("asset"), str) or not pin["asset"]:
                errors.append(f"{name}: {platform} needs an asset")
            expected = f"https://github.com/{data.get('repo')}/releases/download/{data.get('tag')}/{pin.get('asset')}"
            if pin.get("url") != expected:
                errors.append(f"{name}: {platform} url must be {expected}")
            if not re.fullmatch(r"[0-9a-f]{64}", str(pin.get("sha256", ""))):
                errors.append(f"{name}: {platform} needs a sha256")
            if not isinstance(pin.get("bytes"), int) or pin["bytes"] <= 0:
                errors.append(f"{name}: {platform} needs a size in bytes")
            else:
                sizes.append(pin["bytes"])
        # The description is where the skills CLI shows the download size.
        if brain_skill.exists() and sizes:
            text = brain_skill.read_text()
            stated = re.search(r"description:.*?(\d+) MB", text)
            if "SIZE" in text.split("---")[1] or not stated:
                errors.append("skills/brain/SKILL.md: the description must state the download size in MB")
            elif not (min(sizes) / 1e6 - 1 <= int(stated.group(1)) <= max(sizes) / 1e6 + 1):
                errors.append(
                    f"skills/brain/SKILL.md: description says {stated.group(1)} MB, brain.json says {min(sizes) / 1e6:.0f} to {max(sizes) / 1e6:.0f} MB"
                )

# One word budget per skill folder, over all its Markdown, so a skill stays as short as it was made. The three
# workflow skills' budgets add up to 1,549, under the cap of 1,550 ([feature 0006]). Raising one is a visible change in a diff.
WORD_BUDGETS = {
    "brain": 500,
    "build-slice": 274,
    "drive-feature": 562,
    "supercharge": 713,
}
for folder in sorted(skill.parent for skill in root.glob("skills/*/SKILL.md")):
    name, words = folder.name, sum(len(doc.read_text().split()) for doc in folder.rglob("*.md"))
    if name not in WORD_BUDGETS:
        errors.append(f"skills/{name}: no word budget; add one to WORD_BUDGETS in scripts/check.py")
    elif words > WORD_BUDGETS[name]:
        errors.append(f"skills/{name}: {words} words, over its budget of {WORD_BUDGETS[name]}")
# The workflow skills name roles, never a harness, ADE or model the README and the guide name ([ADR 0009]).
NAMED = r"\b(omp|claude|codex|orca|sonnet|opus|haiku|fable|mythos|gpt|gemini|muse|kimi|glm|qwen|deepseek|gh)(?![a-z])"
for name in ("supercharge", "drive-feature", "build-slice"):
    for doc in sorted(f for f in (root / "skills" / name).rglob("*") if f.is_file()):
        for word in sorted({found.lower() for found in re.findall(NAMED, doc.read_text(errors="ignore"), re.I)}):
            errors.append(f"{doc.relative_to(root)}: names {word}; a workflow skill names roles, not tools or models")

# What ADR 0005 removed is named nowhere that describes today (ADRs and feature docs are history).
REMOVED = (
    "brain check", "brain init", "--terms", "--about", "--kind", "--since", "--status",
    "--changed", "BRAIN.md", "`touches`", "/brain refresh", "ship step", "brain-stale",
)
today = [root / "README.md", root / "AGENTS.md", root / "docs/PRODUCT.md", root / "docs/ARCHITECTURE.md"]
today += sorted(root.glob("docs/guide/*.md")) + sorted(root.glob("skills/**/*.md")) + sorted(root.glob("skills/brain/*.yml"))
for doc in today:
    if doc.exists():
        for word in REMOVED:
            if word in doc.read_text():
                errors.append(f"{doc.relative_to(root)}: mentions {word}, which no longer exists")

for doc in sorted(root.rglob("*.md")):
    if {".git", "target", "assets"} & set(doc.relative_to(root).parts):
        continue
    for target in re.findall(r"\]\(([^)\s]+)\)", doc.read_text()):
        if re.match(r"[a-z]+:", target) or target.startswith("#"):
            continue
        if not (doc.parent / target.split("#")[0]).exists():
            errors.append(f"{doc.relative_to(root)}: broken link {target}")

print("\n".join(errors) or "ok")
sys.exit(1 if errors else 0)
