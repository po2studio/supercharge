"""Tests for the frontmatter, `skills/brain/brain.json` and word-budget rules in check.py: `python3 -m unittest scripts/test_check.py`."""

import ast
import copy
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CHECK = Path(__file__).resolve().parent / "check.py"
# The budgets as check.py states them, so a raised budget needs no edit here.
BUDGETS = next(
    ast.literal_eval(n.value)
    for n in ast.parse(CHECK.read_text()).body
    if isinstance(n, ast.Assign) and n.targets[0].id == "WORD_BUDGETS"
)
PLATFORMS = ["linux-x64", "linux-arm64", "macos-arm64", "macos-x64"]
SKILL = "---\nname: brain\ndescription: Search your documents (175 MB download on first use). Answers from files.\n---\n\n# brain\n"
GOOD = {
    "version": "0.1.0",
    "tag": "brain-v0.1.0",
    "repo": "o/r",
    "platforms": {
        p: {
            "asset": f"brain-{p}",
            "url": f"https://github.com/o/r/releases/download/brain-v0.1.0/brain-{p}",
            "sha256": "a" * 64,
            "bytes": 175_000_000,
        }
        for p in PLATFORMS
    },
}


def check(pins, raw=None):
    """Runs check.py on a tree holding only the brain skill; returns (exit code, output)."""
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "scripts").mkdir()
        shutil.copy(CHECK, Path(tmp) / "scripts/check.py")
        skill = Path(tmp) / "skills/brain"
        skill.mkdir(parents=True)
        (skill / "SKILL.md").write_text(SKILL)
        if raw is not None:
            (skill / "brain.json").write_text(raw)
        elif pins is not None:
            (skill / "brain.json").write_text(json.dumps(pins))
        run = subprocess.run([sys.executable, str(Path(tmp) / "scripts/check.py")], capture_output=True, text=True)
        return run.returncode, run.stdout


class BrainPins(unittest.TestCase):
    def assert_rejected(self, pins, needle):
        code, out = check(pins)
        self.assertEqual(code, 1, out)
        self.assertIn(needle, out)

    def assert_rejected_text(self, raw, needle):
        code, out = check(None, raw)
        self.assertEqual(code, 1, out)
        self.assertIn(needle, out)

    def test_complete_pins_pass(self):
        self.assertEqual(check(GOOD), (0, "ok\n"))

    def test_pins_are_required(self):
        self.assert_rejected(None, "brain.json: missing")

    def test_the_pins_must_be_an_object(self):
        for text in ("null", "[]", '"x"', "0"):
            self.assert_rejected_text(text, "must be a JSON object")

    def test_an_empty_or_broken_file_is_rejected(self):
        self.assert_rejected_text("{}", "tag must be")
        self.assert_rejected_text("{", "brain.json:")
        self.assert_rejected_text('{"unparsable": false}', "tag must be")

    def test_all_four_platforms_are_required(self):
        pins = copy.deepcopy(GOOD)
        pins["platforms"] = {}
        self.assert_rejected(pins, "platforms must be exactly")
        pins = copy.deepcopy(GOOD)
        del pins["platforms"]["macos-x64"]
        self.assert_rejected(pins, "platforms must be exactly")

    def test_each_platform_needs_asset_url_sha256_and_bytes(self):
        for key, bad, needle in [
            ("asset", "", "needs an asset"),
            ("url", "https://elsewhere/x", "url must be"),
            ("sha256", "abc", "needs a sha256"),
            ("bytes", 0, "needs a size in bytes"),
        ]:
            pins = copy.deepcopy(GOOD)
            pins["platforms"]["linux-x64"][key] = bad
            self.assert_rejected(pins, needle)
            del pins["platforms"]["linux-x64"][key]
            code, _ = check(pins)
            self.assertEqual(code, 1, key)

    def test_tag_follows_the_version(self):
        pins = copy.deepcopy(GOOD)
        pins["tag"] = "brain-v9.9.9"
        self.assert_rejected(pins, "tag must be brain-v0.1.0")

    def test_the_description_states_the_pinned_size(self):
        pins = copy.deepcopy(GOOD)
        for pin in pins["platforms"].values():
            pin["bytes"] = 400_000_000
        self.assert_rejected(pins, "description says 175 MB")


def check_tree(files):
    """Runs check.py on a tree of the brain skill, its pins and `files` (path to text)."""
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "scripts").mkdir()
        shutil.copy(CHECK, Path(tmp) / "scripts/check.py")
        everything = {"skills/brain/brain.json": json.dumps(GOOD), "skills/brain/SKILL.md": SKILL, **files}
        for path, text in everything.items():
            (Path(tmp) / path).parent.mkdir(parents=True, exist_ok=True)
            (Path(tmp) / path).write_text(text)
        run = subprocess.run([sys.executable, str(Path(tmp) / "scripts/check.py")], capture_output=True, text=True)
        return run.returncode, run.stdout


class BrainIsShortAndSimple(unittest.TestCase):
    def test_the_brain_skill_stays_within_its_budget(self):
        budget = BUDGETS["brain"]
        self.assertEqual(budget, 500)
        within = SKILL + " ".join(["word"] * (budget - len(SKILL.split())))
        self.assertEqual(check_tree({"skills/brain/SKILL.md": within}), (0, "ok\n"))
        code, out = check_tree({"skills/brain/SKILL.md": within + " word"})
        self.assertEqual(code, 1)
        self.assertIn(f"skills/brain: {budget + 1} words, over its budget of {budget}", out)

    def test_a_workflow_skill_names_no_harness_ade_or_model(self):
        skill = "---\nname: build-slice\ndescription: Builds.\n---\n\n"
        roles = skill + "Start a fresh builder. Issues live on GitHub. With the `brain` skill installed, search it.\n"
        self.assertEqual(check_tree({"skills/build-slice/SKILL.md": roles}), (0, "ok\n"))
        for word in ("omp", "Claude Code", "Orca", "sonnet", "Kimi K3.1 Pro", "Qwen4-Max", "`gh`"):
            code, out = check_tree({"skills/build-slice/SKILL.md": skill + f"Use {word} here.\n"})
            self.assertEqual(code, 1, word)
            self.assertIn("skills/build-slice/SKILL.md: names", out)
        # A file beside or below SKILL.md is part of the skill.
        code, out = check_tree({"skills/build-slice/SKILL.md": skill, "skills/build-slice/reference/notes.md": "Ask Orca.\n"})
        self.assertEqual(code, 1)
        self.assertIn("skills/build-slice/reference/notes.md: names orca", out)
        code, out = check_tree({"skills/build-slice/SKILL.md": skill, "skills/build-slice/reference/notes.txt": "Ask Orca.\n"})
        self.assertEqual(code, 1)
        self.assertIn("skills/build-slice/reference/notes.txt: names orca", out)

    def test_no_doc_describes_what_was_removed(self):
        for word in ("brain check", "--terms", "BRAIN.md", "/brain refresh", "ship step"):
            code, out = check_tree({"README.md": f"# R\n\nRun {word} now.\n"})
            self.assertEqual(code, 1, word)
            self.assertIn(f"mentions {word}", out)
        # History keeps its words.
        self.assertEqual(check_tree({"docs/adr/0003-x.md": "# 3\n\nBRAIN.md\n"}), (0, "ok\n"))


class EachSkillHasAWordBudget(unittest.TestCase):
    HEAD = "---\nname: build-slice\ndescription: Builds.\n---\n\n"

    def skill(self, words):
        return self.HEAD + " ".join(["word"] * (words - len(self.HEAD.split())))

    def test_a_skill_at_its_budget_passes(self):
        budget = BUDGETS["build-slice"]
        self.assertEqual(check_tree({"skills/build-slice/SKILL.md": self.skill(budget)}), (0, "ok\n"))

    def test_a_skill_over_its_budget_fails_naming_the_skill_its_count_and_its_budget(self):
        budget = BUDGETS["build-slice"]
        code, out = check_tree({"skills/build-slice/SKILL.md": self.skill(budget + 1)})
        self.assertEqual(code, 1)
        self.assertIn(f"skills/build-slice: {budget + 1} words, over its budget of {budget}", out)

    def test_every_markdown_file_in_the_folder_counts(self):
        budget = BUDGETS["build-slice"]
        files = {"skills/build-slice/SKILL.md": self.skill(budget), "skills/build-slice/reference/notes.md": "word\n"}
        code, out = check_tree(files)
        self.assertEqual(code, 1)
        self.assertIn(f"skills/build-slice: {budget + 1} words, over its budget of {budget}", out)

    def test_a_skill_with_no_budget_fails(self):
        skill = "---\nname: new-skill\ndescription: Does.\n---\n\nShort.\n"
        code, out = check_tree({"skills/new-skill/SKILL.md": skill})
        self.assertEqual(code, 1)
        self.assertIn("skills/new-skill: no word budget", out)


class FrontmatterIsPlainYaml(unittest.TestCase):
    def test_a_description_with_a_colon_and_space_is_rejected(self):
        skill = "---\nname: build-slice\ndescription: Builds. Use when: asked.\n---\n"
        code, out = check_tree({"skills/build-slice/SKILL.md": skill})
        self.assertEqual(code, 1)
        self.assertIn("skills/build-slice/SKILL.md: description is a plain YAML value", out)

    def test_other_misparsed_plain_values_are_rejected_and_quoted_ones_pass(self):
        for value in ("Builds #1", "\"a\" b: \"c\"", "a:\tb", "Builds:", "*Builds", "[Builds] it", "- Builds"):
            skill = f"---\nname: build-slice\ndescription: {value}\n---\n"
            self.assertEqual(check_tree({"skills/build-slice/SKILL.md": skill})[0], 1, value)
        skill = '---\nname: build-slice\ndescription: "Use when: asked."\n---\n'
        self.assertEqual(check_tree({"skills/build-slice/SKILL.md": skill}), (0, "ok\n"))

    def test_the_real_skills_pass(self):
        root = CHECK.parent.parent
        run = subprocess.run([sys.executable, str(CHECK)], capture_output=True, text=True, cwd=root)
        self.assertEqual((run.returncode, run.stdout), (0, "ok\n"))


if __name__ == "__main__":
    unittest.main()
