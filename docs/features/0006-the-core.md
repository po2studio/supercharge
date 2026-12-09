# 0006: The core, written again from scratch

Issue: none; the owner asked for it in the session, 2026-12-07.

## Why
As one issue after another was fixed, the edge cases built up. The skills are now big enough that they work worse than they did at the start: humans don't read them through, and models start ignoring parts of them.

## What changes
The workflow skills are written again from the owner's plan below, with nothing carried over that the plan doesn't say or an agent wouldn't get wrong without. A human can read all of it quickly.

### The owner's plan

**Entry point.** `/supercharge <request>`. On first use in a project it writes the settings and the docs below, and asks the human to check them. After that it plans.

**Settings (in AGENTS.md).**
- `issues`: where issues live (`github`, another tracker, or `none`, which keeps the slice checklist in the spec).
- `docs`: the folder for the docs, specs and ADRs.

**Docs.** Short, and true today. Plans and history live in specs, ADRs and git.
- `AGENTS.md`: how to run, test and review; the settings.
- `PRODUCT.md`: what it does, for whom, and the core user flows.
- `ARCHITECTURE.md`: how it's built, and the external services.
- `BUSINESS.md`, `DESIGN.md`: only when there is something to say.

**Flow.**
1. **Plan.** Turn the request into a feature spec: why, what changes, acceptance criteria, out of scope. Cut it into vertical slices, each with its own acceptance criteria, and mark which can be built in parallel. Hard-to-reverse decisions become ADRs, and the human signs off on each. Open one issue a human can read, with a link to the spec and the slice checklist. The human approves the plan.
2. **Drive.** Started from the issue, in a fresh session. Starts a builder per slice, in parallel where marked. Writes no code and reads no diffs.
3. **Build.** Write the slice's acceptance tests first and see them fail. Build with TDD until they pass. Delete the acceptance tests, keep the unit tests, and make sure every core user flow has an end-to-end test. Report to the orchestrator.
4. **Review.** One reviewer with a fresh context, on a different model where the harness has one, checks the code against the acceptance criteria. A finding names the criterion it breaks or the way a user loses data or gets stuck. The builder fixes once. There is no second review. The orchestrator settles disputes only.
5. **Hand over.** When every slice is merged: update the docs the change made untrue, open one PR, and give testing steps with a preview or dev server, a login and sample data ready. The human tests and says go.

**Rules that always hold.**
- What the human wrote is binding.
- Ask when a wrong guess would record wrong data or be hard to undo. Otherwise decide, and write the assumption down.
- A slice works end to end and shows something.
- An accepted ADR is never edited, only superseded.
- Report what was checked, not what is suspected.

**Harnesses and ADEs.** The skills name roles, never tools or models: a fresh subagent, a different model, a worktree per builder. Each harness does these its own way. Where an ADE has its own skill for worktrees or sessions, use that; otherwise use the harness's.

**Left out on purpose.** Risk levels, the direct and ticket routes, the brain, run write-ups, and any line that names a specific harness, ADE or model.

## Acceptance criteria
1. There are three workflow skills, one per role: `supercharge` (setup and plan), `drive-feature` (drive, review, hand over) and `build-slice` (build). `living-docs` and `adr` are gone, and `brain` is unchanged.
2. The skills say each step of the plan's flow and each of its five rules, in the skill of the role that acts on it.
3. The settings block the skills write has `issues`, `docs` and `ci_budget` and nothing else. No skill reads `risk` or `approve`.
4. No file in the three skills names a harness, an ADE or a model that this repo's README and guide name, and `python3 scripts/check.py` fails when one does. Each carries at most one line about the brain.
5. The three skills' Markdown, templates included, is at most 1,550 words (4,595 before), and `scripts/check.py` holds a budget for each skill folder.
6. PRODUCT, ARCHITECTURE, the guide, the README (at most 900 words, with the six stacks) and `AGENTS.md` describe this, and none still describes `risk`, `approve`, the ticket route, a PR per slice, or the `living-docs` and `adr` skills as current.
7. `python3 scripts/check.py` and `python3 -m unittest scripts/test_check.py` pass.
8. A tiny change (small, obvious and low-risk) is made by `supercharge` in the session, tests first, with no spec, issue or subagents, and ends in a PR the human approves.

## Out of scope
- The `brain` skill, the `brain/` crate and its guide, beyond sentences the change made untrue.
- The model stacks.
- Moving old projects' settings: an old block's extra keys are ignored.

## Assumptions
Agreed by the owner on 2026-12-07 ([ADR 0009](../adr/0009-the-core-three-skills-by-role.md)):
- `supercharge` runs when asked, not on every change in a set-up project.
- Three skills; setup and the ADR format live in `supercharge`.
- One PR per feature: the spec and ADRs go on the feature branch, and there are no slice PRs.
- The orchestrator passes the reviewer's findings on as they are.
- The rewrite is done in the planning session as one slice and one PR, with one independent review.

Added by the owner on 2026-12-07, after reading the first draft:
- Triage is worth keeping for tiny changes only: they are just made, in the session. Subagents are overkill for them. This brings back the direct route the plan left out, without its builder and reviewer.
- The stops are the plan and the merge; anything else stops only when the human's input is needed.
- A missing settings key takes its default, so a block from an earlier version works without `issues`.
- `ci_budget` stays: an issue whenever CI goes over it was genuinely useful. With one PR per feature, `drive-feature` checks it at hand-over.
- The skills know about the brain after all, in one line each: the planner and the builders search it before they ask or assume, and the orchestrator runs its update step after the merge.
- Testing uses the PR's preview where CI deploys one; the agent starts a dev server only when there is none.
- An acceptance test that is a core flow's end-to-end test stays; only the others are deleted.
- `runs/` is removed, with its convention in `AGENTS.md`. Links to the write-ups now point into the repo's history.
- Asked to refresh the docs, `supercharge` follows the same setup steps: docs drift when changes are made outside the workflow.
- The testing steps include what only a human can check; there is no separate list.

Added after two test runs on 2026-12-08, where the same request was built with the skills (63 minutes, $11.08) and with no skills (11 minutes, $5.15) to the same quality:
- The planner cuts as few slices as the work allows and prefers the cut that runs in parallel: three slices in a row took 36 minutes.
- The spec asks only for what was asked: the planner's extra requirements caused the run's one real defect.
- The reviewer brief calls a case that needs rare timing or input nobody would type a note: 8 of 13 findings were such cases, and fixing them took about 17 of 58 build minutes.
- Builders edit no doc but "How to review": theirs grew the docs from about 570 to 2,480 words.
- The cap went from 1,500 to 1,550 words for these lines.

Added after a second comparison on 2026-12-08, with the stack fixed (no skills: 9 minutes and $2.42 on one model, 6 minutes and $1.16 on a cheaper one; skills: 33 minutes and $5.89):
- One slice: a builder can build a whole small app in one go, and the plan cuts only work much bigger than that. Two wordings failed first. "Unless parts can be built in parallel" still cut three slices, in two rounds of 11 to 13 minutes each: nearly any work can be split in parallel. "Unless the work is too big for one builder" cut three in a row: the planner had nothing to measure "too big" against.
- Setup and security are the builder's, asked for or not, and a security hole is a review finding: the skills' app had no security headers and no secure cookie, which both other apps had unasked, because no criterion named them.
- A slice merges with no PR: the orchestrator had told each builder to open one, against "one PR per feature".
- The builder writes a test for each acceptance criterion first, sees it fail, and keeps it. This replaces the acceptance tests that were written and then deleted, and the rule that every core flow has an end-to-end test (through a browser for a UI): half the builders skipped the deleting, the browser tests took CI from 12 to 56 seconds, and the builds with no skills caught every planted bug with 17 to 37 plain tests.
- The spec template holds the acceptance criteria once: under the one slice's name, or under each slice when there are several.
- Before it reports, the builder uses the result once the way a user would. With the browser rule gone, a builder tested over HTTP only and reported an app whose forms a real browser could not submit, with every test passing; the review caught it.

Added by the owner on 2026-12-09, after the merge:
- The builder uses TDD: a test first, seen failing, then the code that makes it pass. Which tests it writes is its call, so the test per acceptance criterion is gone.
- Before it reports, the builder checks each acceptance criterion the way a user would, for example in a browser. "Use it once" could be met by one click through; this check, not a written test, now ties the build to the criteria.

Decided without asking:
- Specs stay in `docs/features/`: one folder, and nothing to move in projects already set up.
- The plan leaves these out, and each is kept as a line or a clause because an agent would get it wrong without it: the spec and ADR paths; the ADR's four parts; questions in one batch with defaults; what a stop says; the tick that lets a new session resume; relaying a builder's question; a plan change mid-build; "no findings" as a valid result; unfixed findings listed in the PR; tests never calling a real external service; the builder keeping "How to review" true; the login in the chat only; cleanup on `go`.

## Slices

### 1: The skills, the docs and the check match the core
The acceptance criteria above.
