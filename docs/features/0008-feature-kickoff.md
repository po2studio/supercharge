# 0008: Start a single feature in the planning session

Issue: [#122](https://github.com/po2studio/supercharge/issues/122)

## Why
After approving one feature, the human has to open a fresh session and start the issue they just approved. That costs a manual step even when there's no choice about what to start. With several features, separate sessions let the human choose when to start each one.

## What changes
At plan review, say what `go` will start. On approval, publish each feature as usual. If the plan covers one feature, the current session continues as `drive-feature`. If it covers more than one, stop and give the human a separate kickoff for each.

## Acceptance criteria
1. Before approval, the human can tell whether `go` will start a build or only publish plans. No build starts before approval.
2. For one feature, `go` pushes the spec and any ADRs to its feature branch, opens its issue and starts `drive-feature` from that issue in the same session. No second prompt or manual command is needed, even with several slices.
3. For two or more features, `go` publishes a separate branch and issue per feature and starts none. The human gets one `/drive-feature <issue URL>` command per feature and instructions to run each in its own fresh session.
4. With `issues: none`, both paths work without issues. Each spec holds its checklist. The session uses the spec path and branch for a single feature, or gives the human those arguments in each separate kickoff command.
5. The README, guide and project docs agree about when a fresh session is needed. Starting or resuming a feature manually still works.

## Out of scope
Tiny changes, how work is sliced, fresh builders and reviewers, and the separate `go` to merge the final PR. No cache or pricing changes.

## Assumptions
- Count distinct feature specs in the plan being approved, not slices, tasks or unrelated open issues. Each feature keeps its own progress record and PR ([usage guide](../guide/usage.md#the-issue)).
- This changes where orchestration starts, not who builds or reviews. The roles and approval stops in [ADR 0009](../adr/0009-the-core-three-skills-by-role.md) still apply.

## Slices

### 1: Start one feature here or give separate kickoffs for several
The acceptance criteria above.
