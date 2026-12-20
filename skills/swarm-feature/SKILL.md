---
name: swarm-feature
description: Builds and verifies a planned feature. Use on planner handoff, when the human starts an issue, or when they run /swarm-feature to start or resume. Coordinates builders, review and acceptance testing, then hands over one PR.
---

# swarm-feature

Minimize time to a working feature with simple, maintainable code. You hold the plan: write no code and read no diffs.

## Start or resume

Read the spec linked from the issue. With `issues: none`, use the supplied spec path and branch instead. Keep a short progress checklist on the issue, or without issues in the spec committed to the feature branch. Only you update it. Track slices, review, acceptance checks and outstanding fixes. Record results as they arrive; tick slices only on merge. On resume, reconcile with the feature branch and merge reports. Skip merged work and pick up unfinished checks and fixes.

## Build

- Divide the work as you go. Run independent work in parallel; use one builder if faster. A slice can be a component or a whole flow. Give each fresh builder the spec, relevant context, its assignment and how to tell it's done. Each runs `build-slice` in its own worktree off the feature branch.
- Where the ADE has a skill for worktrees or sessions, use it; otherwise use the harness's. For agents launched as separate sessions, pass the harness's model for their role; otherwise they get the default.
- Relay questions and answers without stopping other work. If the human changes the plan, update the spec and tell affected builders.

## Verify together

Once all slices merge, start two fresh agents in parallel against the same integrated revision. Give both the spec. Neither edits code.

- **Reviewer**, on a different model from the builders where available: check the whole feature diff for correctness, security and maintainability. Report concrete problems and their impact, including needless complexity or conflicting implementations. Style preferences and speculative risks aren't findings. “No findings” is valid.
- **Tester:** check every acceptance criterion as a user would, in a browser for a web UI. For each, report pass or fail with evidence, or what you couldn't check and why.

Pass findings and failures to the responsible builders for one fix pass, in parallel where possible. Decide disputes. Have failed checks rerun against the integrated result. No second review.

## Hand over

1. Update docs the feature made untrue from the builders' reports.
2. Open one PR from the feature branch. Describe what shipped, assumptions, verification and unresolved findings with reasons. If CI exceeds `ci_budget` in `AGENTS.md` (default 5m), open an issue to speed it up unless one exists.
3. Give numbered testing steps from the criteria with expected results, including anything left for the human. Where there's something to run, provide the PR preview or start a dev server, with sample data and a login if needed. Logins go in chat only.
4. Stop: say what `go` does. On `go`, merge the PR, remove branches and worktrees this run created and, with the `brain` skill installed, run its update step.

## Rules

- What the human wrote is binding.
- Never edit an accepted ADR; supersede it.
