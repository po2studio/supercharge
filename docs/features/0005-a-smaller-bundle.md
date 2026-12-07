# 0005: A smaller bundle that builds the same way

Feature issue: [#103](https://github.com/po2studio/supercharge/issues/103). Status: **shipped**.

## Why
The skills have grown with every fix. `build-slice` went from 330 words on 2026-10-12 to 2,197 today, and the six skills together are 6,146. The first real project ran on the 2026-10-29 version, with a one-line review rule, and shipped 21 PRs in five days without the process breaking ([run](https://github.com/po2studio/supercharge/blob/36eee07a67ca0f7e0c63fc47e3ce96835f0cfa04/runs/2026-10-22-first-real-project.md)). The latest run, on today's skills ([run](https://github.com/po2studio/supercharge/blob/36eee07a67ca0f7e0c63fc47e3ce96835f0cfa04/runs/2026-12-06-supercharge-agents-feature-1.md)), spent most of its time in review and fix loops. The rules added to stop reviews flagging what doesn't matter ([ADR 0007](../adr/0007-the-session-decides-which-findings-get-fixed.md)) made a loop of their own. Builders also skipped test-first and kept their acceptance tests, although that rule hasn't changed since October: it now sits in a 2,200-word skill, written as an outcome, with no reason given.

The owner waits on the loops and reads the stops. The builders follow skills too long to hold. The owner's read: the more the bundle adds, the worse it gets.

## Deliverables
- One review and one fix pass per slice ([ADR 0008](../adr/0008-one-review-one-fix-pass.md)).
- In the review pack, a place to try each change, with sample data and a test login, replaces screenshot uploads.
- Every line of the six skills audited and cut to what the pipeline or a real run needs. Each cut slice's PR lists what was kept, cut or reworded, and why.
- Inside that pass, the run's recommendations that survived the brainstorm:
  - test-first as the builder's first instruction, with its reason;
  - no instruction to edit an accepted ADR;
  - a short path for plan changes during a build;
  - guarantees that rest on untried third-party behaviour;
  - a feature's own `risk` used over the project's.
- A word budget per skill, enforced by `scripts/check.py`.
- PRODUCT, ARCHITECTURE, the guide, the README and `AGENTS.md` match.

## Acceptance criteria
1. A slice's review is one review on a different model and at most one fix pass. The orchestrator sends the builder only findings that meet ADR 0008's rule, the builder fixes them or objects once, and the review has passed when the fixes are pushed and CI is green. No skill starts a second reviewer for a slice.
2. No skill or doc lets `risk` decide which findings are fixed. It sets how readily agents ask about business rules and how many edge-case tests a builder writes, using the feature's own `risk` where its doc sets one.
3. A `slice` or `merge` stop gives a place to try the change (as the settled rule says), with sample data, a test login in the chat stop only, and numbered steps from the acceptance criteria. No skill asks for screenshots or `gh --attach`. A project with nowhere to try a change gets a place from its first slice that has something to try, recorded in `AGENTS.md`'s "How to review".
4. The first instruction in how a builder works says:
   - write each acceptance test first and see it fail;
   - test-drive the inside;
   - delete the acceptance tests once green, keeping the unit tests and the core-flow end-to-end tests;
   - why, in one clause.
5. No skill tells an agent to edit an accepted ADR's body. A changed decision is a new ADR, and the old one's status line is all that changes.
6. `drive-feature` says what to do when the owner changes the plan during a build, as the settled rule says.
7. `supercharge` has the planner mark any guarantee that rests on third-party behaviour nobody has run (SDK internals, provider billing, platform limits). It then plans either a spike in slice 1 with a stated fallback, or the weaker form that can be checked, saying what would strengthen it.
8. Every line of the six skills is kept, cut or reworded by the audit rule, and the cut slices' PR descriptions hold the ledger.
9. `build-slice`, `drive-feature` and `supercharge` together are at most 3,100 words (4,713 today). The six skills together are at most 4,400 (6,146 today).
10. `python3 scripts/check.py` fails when a skill is over its budget, naming the skill, its word count and its budget.
11. A feature planned with sub-issues has no path of its own: no skill or doc mentions slice sub-issues, or the `slice` and `feature:NNNN` labels.
12. PRODUCT, ARCHITECTURE, the guide (`usage.md`, `config.md`, `models.md`, `brain.md`), the README (at most 900 words, the six stacks) and `AGENTS.md` describe all of this. None still mentions screenshots in the review pack, a second review, or `risk` tiers for findings.
13. `python3 scripts/check.py` and `python3 -m unittest scripts/test_check.py` pass.

## Core flows
No new flow. In [PRODUCT.md](../PRODUCT.md):
- **Start a request:** planning marks guarantees that rest on untried third-party behaviour.
- **Build a feature:** plan changes during a build; the review; no path for sub-issues.
- **Build a slice or ticket:** the review and the review pack.

No end-to-end harness is set up: skill text has no runtime ([AGENTS.md](../../AGENTS.md)).

## Out of scope
- New rules beyond those listed, and any new skill.
- The `brain/` crate and binary.
- The pipeline itself: plan, slices, `drive-feature`, `build-slice`, the finish with `living-docs`.
- These recommendations from the run, as written:
  - labelling findings realistic or contrived;
  - a round cap;
  - a fallback reviewer model;
  - keeping acceptance tests;
  - an ADR line in every brief.
- The model stacks.

## Risk
Medium, the project default. A cut line can lose a behaviour silently, since nothing runs skill text until a real run. The ledger is what the reviewer checks each cut against.

## Settled rules
**What's worth fixing.** ADR 0008's rule, word for word wherever a skill or doc states it.

**The audit.** Each rule in a skill falls into one of three bins:
- **pipeline:** the plan, build and finish contract, issues, stops, merges;
- **evidence:** a run write-up, an issue, an ADR or an owner decision in a doc put it there; cite it;
- **neither:** cut it.

Kept lines are reworded shorter wherever the same behaviour fits in fewer words. A rule isn't cut by moving it to another skill. The ledger is a table in the PR description (rule | kept, cut or reworded | why, with the citation); it isn't committed.

**The brain.** Each skill other than `brain` carries at most one line about it, pointing at the `brain` skill's "Before asking" and "Update step", which already say when to search and when to update.

**Where to try it.** The first that exists:
1. the PR's preview deploy;
2. a staging site the docs name;
3. a local run on the fakes, with seeded sample data and a test login the builder made.

A builder with none sets up the local run and records it in "How to review". A hosted place to try it commits outside the codebase, so it's a `proposed` ADR. The login appears in the chat stop only, never in a PR, issue, commit or doc.

**Plan changes during a build.** In `drive-feature`:
1. A changed decision is a new ADR; the old one changes only its status line.
2. The feature doc is edited on the feature branch, and reaches `main` at the finish.
3. Active builders are told what changed, and to merge the feature branch before they report.
4. A slice the change invalidates is reworked by the builder that holds it.

**Risk.** A feature doc's `risk` overrides the project's for that feature, with its reason.

**Word budgets.** One per skill, in `scripts/check.py`: its count after the cuts, plus at most 10%. Raising a budget is a visible change in a diff.

## Assumptions and decisions
- **Owner, 2026-12-06 (brainstorm):**
  - one review and one fix pass, the orchestrator deciding once ([ADR 0008](../adr/0008-one-review-one-fix-pass.md));
  - `risk` no longer decides which findings are fixed;
  - a cut-first pass over the whole bundle;
  - the test rule stays as it is, and the fix is getting builders to follow it;
  - acceptance tests are deleted, and the core-flow end-to-end tests are kept;
  - no fallback for reviewer refusals;
  - the review pack uses a real place to try the change, with data, a login and steps, not screenshots.
- *Assumptions, not asked:*
  - **The sub-issue path is dropped.** `supercharge` hasn't created a slice sub-issue since feature 0004, and this repo has none open. A project still mid-build on one would finish it by hand.
  - **The ledger lives in PR descriptions, not in a committed file.**
  - **The builder of slice 5 decides where the budgets live** in `scripts/check.py`.
- **No ADR beyond 0008:** no new component, service or storage.
- **At shipping, AC 9's totals were not met.** The audit cut every rule without evidence; what's left has evidence behind it. `build-slice`, `drive-feature` and `supercharge` are 3,819 words (target 3,100), and the six skills are 5,148 (target 4,400). The owner decides at the `merge` stop. The budgets in `scripts/check.py` hold today's counts.

## Slices
1 and 3 together; 2 after 1; 4 after 2 and 3; 5 after 4. Slices 1, 2 and 4 all rewrite `build-slice` and `drive-feature`, so they run one after another. Slice 3 touches only the planning skills; where it shares PRODUCT, ARCHITECTURE or the guide with slice 1, it edits different paragraphs.
- [ ] 1: One review and one fix pass per slice
- [ ] 2: Try each change in a real place, not from screenshots
- [ ] 3: The planning skills, cut to what earns its place
- [ ] 4: The build skills, cut to what earns its place
- [ ] 5: A word budget per skill that the check enforces

### Slice 1: One review and one fix pass per slice
**Acceptance criteria** (feature AC 1, 2, 13)
1. `build-slice`'s review paragraphs follow ADR 0008:
   - one reviewer, started by the orchestrator once the PR is open and CI green;
   - the reviewer brief states the finding rule;
   - the orchestrator sends findings once, and the builder fixes them or objects once;
   - the review has passed when the fixes are pushed and CI is green;
   - no second reviewer;
   - unsent findings and notes are listed with their reasons.
2. `risk` no longer appears in which findings are sent: not in `build-slice`, `drive-feature`, PRODUCT's review rule, or the guide (`usage.md` "How a review goes", `config.md` `risk`, `models.md`).
3. ARCHITECTURE's component line points at ADR 0008 as well as 0007.
4. `python3 scripts/check.py` passes.

**Dependencies:** none. **Build with:** 3.
**Touches:** `skills/build-slice/SKILL.md` (Starting a builder: the two review paragraphs; Done means: the review item; How to work: the rigour line), `skills/drive-feature/SKILL.md` (review and merge wording), `docs/PRODUCT.md` (flow 3, the orchestrator rule), `docs/ARCHITECTURE.md` (Components), `docs/guide/usage.md`, `docs/guide/config.md`, `docs/guide/models.md`.
**Risks:** the finding rule is the whole filter, so a looser paraphrase brings the loop back. State it word for word.

### Slice 2: Try each change in a real place, not from screenshots
**Acceptance criteria** (feature AC 3, 13)
1. `build-slice`'s review pack gives where to try it, as the settled rule says, plus sample data, numbered steps from the criteria and the login in the chat stop only. The screenshot item and every `gh --attach` instruction are gone.
2. A builder whose project has nowhere to try a change sets up the local run and records it in `AGENTS.md`'s "How to review". A hosted one is a `proposed` ADR.
3. `drive-feature`'s `slice` stop and finish step 4 give where to try the feature branch, and no screenshots.
4. PRODUCT's rule on the human acting at stops, the guide's "Review packs" in `usage.md`, and the README's example stop match.
5. `python3 scripts/check.py` passes.

**Dependencies:** after 1 (the same skills, PRODUCT and `usage.md`).
**Touches:** `skills/build-slice/SKILL.md` (Done means: the review-pack item; Review pack), `skills/drive-feature/SKILL.md` (the `slice` stop, finish step 4), `docs/PRODUCT.md` (the human acts only at the `approve` steps), `docs/guide/usage.md` (Review packs), `README.md` (the example stop).
**Risks:** a UI change now has no picture in the PR. The human has to open the place to try it, so that place has to work the first time.

### Slice 3: The planning skills, cut to what earns its place
**Acceptance criteria** (feature AC 7, 8, 12, 13; part of 9)
1. `supercharge`, `living-docs`, `adr` and `brain` are audited by the settled rule, with the ledger in the PR description.
2. `supercharge` marks guarantees that rest on untried third-party behaviour, as feature AC 7 says.
3. `supercharge`, `living-docs` and `adr` each carry at most one line about the brain, as the settled rule says.
4. `supercharge` names the feature's `risk`, with its reason when it differs from the project's.
5. The four skills together are shorter than today's 2,899 words.
6. PRODUCT (flow 1), ARCHITECTURE (the brain line) and the guide match.
7. `python3 scripts/check.py` passes.

**Dependencies:** none. **Build with:** 1.
**Touches:** `skills/supercharge/SKILL.md`, `skills/supercharge/issue-template.md`, `skills/living-docs/SKILL.md`, `skills/adr/SKILL.md`, `skills/brain/SKILL.md`, `docs/PRODUCT.md` (flow 1), `docs/ARCHITECTURE.md` (Components: the brain line), `docs/guide/usage.md`, `docs/guide/brain.md`.
**Risks:** `brain`'s first-run and download rules guard against an unasked 176 MB download. Keep them.

### Slice 4: The build skills, cut to what earns its place
**Acceptance criteria** (feature AC 4, 5, 6, 8, 11, 12, 13; part of 2 and 9)
1. `build-slice` and `drive-feature` are audited by the settled rule, with the ledger in the PR description.
2. The test-first instruction comes first in `build-slice`'s How to work, as feature AC 4 says.
3. `drive-feature`'s finish no longer tells an agent to fix drift in ADRs. A changed decision is a new ADR there and in `build-slice`'s docs rule.
4. `drive-feature` has the plan-change steps from the settled rule.
5. `build-slice` takes `risk` from the feature doc when the doc sets one, else from `AGENTS.md`.
6. The sub-issue path is gone from both skills, PRODUCT (flows 2 and 3, the Issues rule), ARCHITECTURE and the README.
7. ADE worktrees are one short rule that points at the ADE's own skill ([ADR 0006](../adr/0006-ade-specifics-from-the-ades-skill.md)).
8. `build-slice`, `drive-feature` and `supercharge` together are at most 3,100 words.
9. `python3 scripts/check.py` passes.

**Dependencies:** after 2 and 3 (the same skills; and slice 3's `supercharge` word count).
**Touches:** `skills/build-slice/SKILL.md`, `skills/drive-feature/SKILL.md`, `docs/PRODUCT.md` (flows 2 and 3, the Issues rule), `docs/ARCHITECTURE.md` (Runtime), `README.md`, `docs/guide/usage.md`, `docs/guide/config.md`.
**Risks:**
- The merge, cleanup and worktree lines came from fixes (#36, `45a4018`, ADR 0006). Find out what each guards against before cutting it.
- A one-issue feature's slice must still tick only through `drive-feature`.

### Slice 5: A word budget per skill that the check enforces
**Acceptance criteria** (feature AC 9, 10, 13)
1. `python3 scripts/check.py` fails when a skill's `SKILL.md` is over its budget, naming the skill, its count and its budget. Each budget is the skill's count after slices 3 and 4, plus at most 10%.
2. `scripts/test_check.py` has a case for a skill over its budget and one within it.
3. `AGENTS.md`'s Checks and the "every line should change behaviour" convention mention the budget.
4. `python3 scripts/check.py` and `python3 -m unittest scripts/test_check.py` pass.

**Dependencies:** after 4.
**Touches:** `scripts/check.py`, `scripts/test_check.py`, `AGENTS.md`.

## Notes for the builder
- `AGENTS.md` has `risk: medium` and `approve: [plan, merge]`. The PR into `main` waits for the owner's `go`. CI runs `python3 scripts/check.py` and the unit tests.
- No smoke run ([AGENTS.md](../../AGENTS.md)): verification is the independent review of the diff against these criteria.
- This feature is built by the skills as installed, before slice 1 changes them. Review every slice as [ADR 0008](../adr/0008-one-review-one-fix-pass.md) says (one review, one fix pass), because it is accepted.
