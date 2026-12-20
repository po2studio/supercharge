# 0009: Plan the outcome, swarm the build, verify the whole feature

Issue: [#124](https://github.com/po2studio/supercharge/issues/124)

## Why
The human wants a working feature as fast as possible and code that's easy to maintain. Today they approve a division of work before the build starts. Every slice has to demonstrate a user outcome and gets its own review and acceptance checks. That rules out useful ways to divide the work and leaves no one checking the assembled feature against the whole spec.

## What changes
`supercharge` plans what to deliver. `swarm-feature` replaces `drive-feature` and decides how to divide the work as it builds. `build-slice` builds and tests its part. Once the parts are together, two fresh agents review the code and try the feature in parallel. The human still gets one PR.

## Acceptance criteria
1. The human approves a spec with one set of observable acceptance criteria and no slices, build order or staffing plan. The issue opens with the start command, why, what changes and a link to the spec. It doesn't repeat the criteria or require a breakdown up front.
2. `/swarm-feature <issue URL>` starts or resumes the build. With `issues: none`, the arguments are the spec path and branch. The [kickoff rules](0008-feature-kickoff.md) hold: one approved feature starts here; several get separate commands and none starts automatically.
3. The orchestrator chooses the fastest route to a finished, maintainable feature. It can use one builder, run independent work in parallel, or change the split as it learns. A slice can cross layers or stay within one. Each builder gets the relevant context, a clear assignment and a way to tell when it's done.
4. A human opening the issue mid-build can see what's merged and what's left, including verification and outstanding fixes. Only the orchestrator updates progress. With `issues: none`, it records progress in the spec on the feature branch instead. A fresh session can resume from that record, the spec and the branch without the original chat. It skips merged work and picks up unfinished checks and fixes.
5. Builders use TDD (see a test fail, make it pass, refactor), run the relevant checks, merge into the feature branch and report what they built and checked. They don't wait for a slice review or have to demonstrate a user flow for a component.
6. Once all work is integrated, the orchestrator starts one fresh reviewer and one fresh tester in parallel on the same feature revision. Neither edits the code. The orchestrator coordinates, writes no code and reads no diffs.
7. The reviewer checks the whole change for correctness, security and maintainability. Findings include concrete problems such as conflicting implementations of the same rule, not style preferences or speculative risks. The tester checks every criterion as a user would, in a browser for a web UI, and reports the evidence for each pass or failure and anything it couldn't check.
8. The orchestrator sends findings to the responsible builders for one fix pass, in parallel where possible. Failed checks are rerun on the integrated result. There's no second full review. The handover identifies unresolved findings with reasons and anything left for the human to verify. The human tests one PR and still decides when to merge.
9. The installed skills, templates, current docs, guide and README agree on the new command, roles and progress record. The project's skill and link checks and their unit tests pass.

## Out of scope
No separate verification skill, new settings, fixed swarm size, mandatory interface planning or per-slice PRs. The tiny-change route and human approval stops stay as they are.

## Assumptions
- Keep [one shared progress record](0004-readable-issues.md). The orchestrator adds and revises a short checklist during the build. It passes working context directly to agents; the issue isn't a transcript. Changes to the approved outcome belong in the spec.
- The command changes cleanly. Existing specs and issues remain usable as context for `/swarm-feature`; no bulk rewrite of historical plans or issues.
- [ADR 0010](../adr/0010-swarm-feature.md) changes the unit of review, not the number of workflow skills.

## Slices

### 1: Plan, build and verify a feature with the new workflow
The acceptance criteria above. This is one slice for the installed workflow building this change, not a section in the new spec template.
