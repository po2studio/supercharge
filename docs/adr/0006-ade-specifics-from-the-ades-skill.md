# 0006: ADE specifics come from the ADE's own skill

Status: superseded by [0009](0009-the-core-three-skills-by-role.md)

## Context

`build-slice` carried a 1,199-character paragraph copied from Orca's `orca-cli` skill: how to find Orca's executable (never a bare `orca` on Linux), detect a workspace, create a child worktree and remove it. It helped only Orca users, was hard to follow, and went stale as Orca changed, while Orca ships a guide that matches the installed version (`orca-ide skills get orca-cli`). The copy was added by PRs #63 (nest builder worktrees under the session's) and #89 (detect Orca by asking its CLI). [Feature 0003](../features/0003-claude-code.md)'s wording rule, to name the capability and a specific tool only in a short clause, applies to ADEs too. Owner chose this option and said `go`, 2026-12-05.

## Decision

- `build-slice` states the ADE rule once, by capability: in an ADE that manages worktrees and has its own skill, each builder's worktree is made through that skill as a child of the session's workspace, from the PR's target branch, without switching the human's view, and removed through the ADE only once merged, never the session's own. Elsewhere the harness's isolation applies, as before.
- Orca's `orca-cli` is named once, as the example. No skill holds an ADE's commands, flags, executable names or detection steps; the ADE's skill does.
- `drive-feature` and `supercharge` point to the rule in `build-slice`. Hand-offs say "start it from your ADE".

## Alternatives

- Always the harness's isolation: loses Orca's sidebar nesting and cleanup.
- Detect Orca only from an environment variable: still tied to one ADE, and the variable can be wrong.
- Keep the copy of Orca's commands: stale as Orca changes, and Orca-only.

## Consequences

Builders follow the installed ADE's own guide, so the bundle no longer breaks when Orca's CLI changes. Support for another ADE needs only that ADE to ship a skill. If an ADE has no skill, builders fall back to the harness's isolation.
