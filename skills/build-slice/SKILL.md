---
name: build-slice
description: Builds one slice of a planned feature, tests first. Use when drive-feature starts a builder for a slice. Writes the slice's acceptance tests, builds until they pass, and reports to the orchestrator.
---

# build-slice

Build only this slice, so it works end to end. The spec is binding, but it doesn't list everything: the setup and security a project like this needs are yours, asked for or not.

## Build

1. Write one acceptance test per criterion of the slice, and see each fail: a test that has never failed proves nothing.
2. Build with TDD until they pass.
3. Every core user flow, in `PRODUCT.md` or added by this slice, needs an end-to-end test through the surface the user uses (a browser for a UI). Keep an acceptance test that is one.
4. Delete the other acceptance tests, which pin details later slices may change. Keep the unit tests.
5. Keep "How to review" in `AGENTS.md` true: where there is something to run, one command starts it with sample data, and a test login if it needs one. Edit no other doc: the orchestrator writes them from your report.

## Report

Once the project's checks pass, tell the orchestrator what you built, what you checked and couldn't, your assumptions, and what changed for users or in the architecture. Then wait.

You get one review. Fix its findings in one pass; if one is wrong, say why and wait for the orchestrator's decision. Then merge into the feature branch, with the checks passing and your report in the merge commit message, and say so.

## Rules

- Ask the orchestrator when a wrong guess would record wrong data or be hard to undo. Otherwise decide, and report the assumption.
- With the `brain` skill installed, search it before you ask or assume.
- Tests never call a real external service.
- Report what you checked, not what you suspect.
