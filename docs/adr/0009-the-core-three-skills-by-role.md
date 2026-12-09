# 0009: The core: three skills by role, fixed stops, one PR

Status: accepted

## Context

Every fix to a run added a rule. The five workflow skills reached 4,425 words, and [feature 0005](../features/0005-a-smaller-bundle.md) cut only 16% from the bundle because its test was "keep what has evidence": every rule had some. Builders skipped rules that sat in a 1,600-word skill, and the owner could no longer read the bundle in one sitting. Most of the bulk came from four things: settings that put a branch in nearly every rule (`risk`, `approve`, three routes), harness and ADE names, orchestrator rules living in the builder's skill, and skills pointing into each other. The owner wrote the core down ([feature 0006](../features/0006-the-core.md)) and agreed these decisions on 2026-12-07.

## Decision

- **Three skills, one per role,** written from the core: `supercharge` plans, `drive-feature` orchestrates, `build-slice` builds. Each holds only what its role acts on. Project setup and the ADR format are part of `supercharge`; `living-docs` and `adr` are gone.
- **A line is in a skill only if** the core says it, or an agent would get it wrong without it and the mistake is hard to undo. A rule that was cut comes back only when the failure recurs, and then it has to fit the budget, or raise it in the same change with the run that shows the need.
- **Three settings,** `issues`, `docs` and `ci_budget`. A missing key takes its default. `risk` and `approve` are gone, and an old block's extra keys are ignored. `ci_budget` stays because it does one thing nothing else does: when a feature's PR takes longer in CI, `drive-feature` opens an issue to speed CI up (owner, 2026-12-07).
- **The stops are fixed:** the docs at setup, the plan with its ADRs, and the final PR. Otherwise an agent stops only when it needs the human's answer. Every ADR is `proposed` until the human signs off.
- **`supercharge` runs when asked:** `/supercharge`, or a request to plan. There is no ticket route. A tiny change (small, obvious and low-risk) skips the plan: `supercharge` makes it in the session, tests first, with no spec, issue or subagents, and opens a PR for the human's `go`. The old direct route was worth having; its builder and reviewer subagents were overkill for a change that size (owner, 2026-12-07).
- **One PR per feature.** The spec and ADRs are committed to the feature branch at the plan's `go`. Slices merge into that branch after their review, with the project's checks passing. The only PR is the one the human tests.
- **One review, and the reviewer applies the rule:** a finding names the criterion it breaks, or the way a user loses data or gets stuck, and a case that needs rare timing or input nobody would type is a note. The orchestrator passes the findings on as they are and decides only when the builder disputes one. One fix pass and no second review, as before.
- **The docs are updated once,** at hand-over, by the orchestrator, from the builders' reports.
- **The skills name roles, never tools or models:** a fresh builder, a reviewer on a different model where the harness has one, a worktree per builder. Where an ADE has its own skill for worktrees or sessions, the skills use it, otherwise the harness's.
- **One line about the brain per skill,** where its role acts: with the `brain` skill installed, the planner and the builder search it before they ask or assume, and the orchestrator runs its update step after the merge. A project's brain answers a question without grep and without loading file after file, so the skills should know it is there (owner, 2026-12-07). Everything else about it stays in the `brain` skill.
- **A word budget per skill folder,** counting every Markdown file in it, and a check that the core skills name no harness, ADE or model.

This supersedes [0006](0006-ade-specifics-from-the-ades-skill.md), [0007](0007-the-session-decides-which-findings-get-fixed.md) and [0008](0008-one-review-one-fix-pass.md). What holds from them is restated above.

## Alternatives

- Audit again and keep what has evidence: feature 0005 did, and got 16%.
- Keep `risk` and `approve` with fewer values: each value is still a branch in every rule that reads it.
- The orchestrator filters the findings (0007): it needs the 75-word rule in the orchestrator's skill, and it judges findings on code it hasn't read.
- A PR per slice: three kinds of PR and their rules, for a check the final PR runs anyway.

## Consequences

The core skills are about 1,550 words, templates included, down from 4,600, and a human can read them in a few minutes. Rules that guarded against real incidents are gone: worktree and merge-conflict handling, the no-remote path, the third-party guarantee mark, builders stopping at security controls. Some of those incidents may recur. No setting makes a project run unattended through the merge or stop after each slice; a human can still ask for an extra stop in a request. CI runs on the final PR unless the project runs it on branches. In a harness without model roles, which model builds and which reviews is the harness's choice, not the bundle's.
