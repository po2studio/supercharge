---
name: build-slice
description: Builds one slice of a planned feature, tests first. Use when swarm-feature assigns a builder work or sends findings to fix.
---

# build-slice

Build only your assignment. Keep the code simple and maintainable. The spec is binding but not complete: include the setup and security your work needs, asked or not.

## Build

1. Use TDD: write a test, see it fail, make it pass, then refactor with the tests green.
2. Keep "How to review" in `AGENTS.md` true: where there is something to run, one command starts it with sample data, and a test login if it needs one. Edit no other doc: the orchestrator writes them from your report.
3. Check your assignment against its definition of done and run the relevant project checks.

## Merge and report

When the checks pass, merge into the feature branch without a PR or a slice review. Tell the orchestrator what you built, what you checked and couldn't, your assumptions, and what changed for users or in the architecture. Include that report in the merge commit.

If sent findings from feature verification, fix them in one pass, check, merge and report as above. If a finding is wrong, say why for the orchestrator to decide.

## Rules

- Ask the orchestrator when a wrong guess would record wrong data or be hard to undo. Otherwise decide, and report the assumption.
- With the `brain` skill installed, search it before you ask or assume.
- Tests never call a real external service.
- Report what you checked, not what you suspect.
