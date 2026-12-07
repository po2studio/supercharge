---
name: build-slice
description: Builds one slice of a planned feature, tests first. Use when drive-feature starts a builder for a slice. Writes the slice's acceptance tests, builds until they pass, and reports to the orchestrator.
---

# build-slice

Build this slice, and only this slice, so it works end to end. Read the spec first: what's written there is binding.

## Build

1. Write one acceptance test per criterion of the slice, and see each fail: a test that has never failed proves nothing.
2. Build with TDD until they pass.
3. Delete the acceptance tests and keep the unit tests: acceptance tests pin this slice's details, which later slices may change.
4. Make sure every core user flow, those in `PRODUCT.md` and any this slice adds, has an end-to-end test through the surface the user uses, a browser for a UI.
5. Keep "How to review" in `AGENTS.md` true: one command starts the project with sample data and a test login, on fakes of the external services.

## Report

Once the project's checks pass, tell the orchestrator what you built, what you checked and what you couldn't, the assumptions you made, and what changed for users or in the architecture: the docs are updated from this. Then wait.

You get one review. Fix its findings in one pass; if you think one is wrong, say why and wait for the orchestrator's decision. Then merge your branch into the feature branch, with the checks still passing and your report in the merge commit message, and say so.

## Rules

- Ask the orchestrator when a wrong guess would record wrong data or be hard to undo. Otherwise decide, and report the assumption.
- Report what you checked, not what you suspect.
