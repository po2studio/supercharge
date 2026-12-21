---
name: swarm-feature
description: Builds and verifies a planned feature. Use on planner handoff, when the human starts an issue, or when they run /swarm-feature to start or resume. Coordinates builders, review and acceptance testing, then hands over one PR.
---

# swarm-feature

Minimize time to a working feature with simple, maintainable code. Inspect code and diffs as needed. Prefer builders for substantial work; build directly when delegation costs more than it saves.

## Start or resume

Read the issue's spec. With `issues: none`, use the supplied spec path and branch. Only you update the progress checklist, on the issue or, without one, in the spec committed to the feature branch. Record integrated work, verification revisions and results, and pending checks and fixes. On resume, reconcile commits and merge reports with the branch; skip integrated work and resume what's pending.

## Build

- Run independent work in parallel. Give fresh builders the spec, context, assignment and definition of done. Each works in its own worktree off the feature branch.
- Use the ADE's worktree or session skill if available, otherwise the harness's. Pass the harness's role model to separate sessions; a separate session takes the default only if launched without a model.
- Use `build-slice` for all implementation and repairs. For direct work, ask the human when a wrong guess risks material harm, wrong data or hard-to-undo decisions. Commit direct work on the feature branch; builders merge there and report. Count only integrated work.
- Relay questions and answers without stopping other work. If the human changes the plan, update the spec and tell affected builders.

## Verify together

Once work is integrated, start two fresh agents in parallel on the same revision, even if you built everything. Give both the approved spec, including intent and criteria. Neither edits code.

- **Reviewer**, on a different model from the implementers where available: check the whole feature diff for correctness, security and maintainability. Report concrete problems and impact, not preferences or speculation.
- **Tester:** exercise the intended flow as a user, in a browser for web UI. Report pass or fail with evidence for every criterion, or a gap and why.

No findings or failures, no extra round. Repair concrete problems, then reuse both agents where possible on the integrated revision. Reviewer checks fixes and impact; tester repeats failed and affected checks, including previously passing flows. Repair and recheck real regressions until resolved or blocked. Rewrites can warrant full verification; don't reopen unchanged work routinely. Settle disputes on evidence.

## Hand over

1. Update only docs made untrue by direct or delegated changes.
2. Open one PR from the feature branch. Describe what shipped, assumptions and verification. Disclose blockers, unresolved findings and unverified behaviour with reasons, never as passes. If CI exceeds `ci_budget` in `AGENTS.md` (default 5m), open an issue to speed it up unless one exists.
3. Give numbered testing steps from the criteria with expected results and remaining human checks. Where runnable, provide the PR preview or start a dev server with sample data and a login if needed. Logins go in chat only.
4. Stop: say what `go` does. On `go`, merge the PR, remove branches and worktrees this run created and, with the `brain` skill installed, run its update step.

## Rules

- What the human wrote is binding.
- Never edit an accepted ADR; supersede it.
