---
name: build-slice
description: Builds one slice of a planned feature, tests first. Use when drive-feature starts a builder for a slice. Writes a test for each acceptance criterion, builds until they pass, and reports to the orchestrator.
---

# build-slice

Build only this slice, so it works end to end. The spec is binding but not complete: the setup and security such a project needs are yours, asked or not.

## Build

1. Write a test for each acceptance criterion first, and see it fail. Build until they pass, and keep them.
2. Keep "How to review" in `AGENTS.md` true: where there is something to run, one command starts it with sample data, and a test login if it needs one. Edit no other doc: the orchestrator writes them from your report.
3. Before you report, use it once the way a user would.

## Report

Once the project's checks pass, tell the orchestrator what you built, what you checked and couldn't, your assumptions, and what changed for users or in the architecture. Then wait.

You get one review. Fix its findings in one pass; if one is wrong, say why and wait for the orchestrator's decision. Then merge into the feature branch, with the checks passing and your report in the merge commit message, and say so.

## Rules

- Ask the orchestrator when a wrong guess would record wrong data or be hard to undo. Otherwise decide, and report the assumption.
- With the `brain` skill installed, search it before you ask or assume.
- Tests never call a real external service.
- Report what you checked, not what you suspect.
