---
name: drive-feature
description: Builds a planned feature. Use on planner handoff, when the human starts an issue, or when they run /drive-feature to start or resume. Starts a builder per slice, has each reviewed once, and hands over one PR to test.
---

# drive-feature

Get every slice of the spec built, reviewed and merged into the feature branch, then hand the human one PR to test. You hold the plan, not the code: write no code and read no diffs.

The issue links to the spec on the feature branch. With `issues: none` you are given the spec and its branch, and its checklist is the record.

## Drive

- Start a fresh builder for each unticked slice, in the spec's order and in parallel where it marks. Each runs `build-slice` in its own worktree, on a branch from the feature branch. Where the ADE has its own skill for worktrees or sessions, use that; otherwise the harness's. A builder or reviewer started as its own session, not a subagent, starts on the default model: pass the one the harness sets for its role.
- Relay a builder's question to the human and the answer back. Keep the other slices going.
- If the human changes the plan, update the spec and tell the builders it affects.

## Review

When a builder reports its slice built, start one reviewer: a fresh context, on a different model where the harness has one. Give it the slice's acceptance criteria, the branch, and this brief:

> Check the code against the acceptance criteria. A finding names the criterion it breaks, a security hole, or the way a user loses data or gets stuck. A case that needs rare timing or input nobody would type is a note, not a finding. Report what you checked, not what you suspect. Fix nothing. "No findings" is a valid result.

Pass the findings to the builder as they are. It fixes them once, or says why one is wrong, and then you decide. There is no second review. The builder merges its slice into the feature branch, with no PR, and you tick it on the issue, or in the spec, committed to the feature branch.

## Hand over

When every slice is merged:

1. Update the docs the feature made untrue, from the builders' reports (also in their merge commits).
2. Open one PR from the feature branch. Its description says what shipped, the assumptions, and the findings not fixed, each with its reason. If its CI takes longer than `ci_budget` in `AGENTS.md` (default 5m), open an issue to speed CI up, unless one is open.
3. Give the human numbered testing steps from the acceptance criteria, each with what they should see, including what only a human can check. Where there is something to run, use the PR's preview if it has one, otherwise a dev server you start, with sample data and a login if it needs one. A login goes in the chat only, never in the repo or the PR.
4. Stop: say what `go` does. On `go`, merge the PR, remove the branches and worktrees this run created, and with the `brain` skill installed run its update step.

## Rules

- What the human wrote is binding.
- An accepted ADR is never edited, only superseded by a new one.
