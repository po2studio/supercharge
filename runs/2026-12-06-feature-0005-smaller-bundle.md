# Feature 0005, a smaller bundle: the first build under one review and one fix pass (2026-12-06)

`drive-feature` on this repo, for [feature 0005](../docs/features/0005-a-smaller-bundle.md) (#103). It was started in the planning session at the owner's request, not in a fresh one. Builders ran on Sonnet (omp `task`) and reviewers on GPT-6.2 Sol (omp `reviewer`), each builder in an Orca child worktree. Config: `risk: medium`, `approve: [plan, merge]`. The skills were the ones installed before the feature, with every slice reviewed under [ADR 0008](../docs/adr/0008-one-review-one-fix-pass.md) from the start.

## Result

- **Five slices and one restore PR** (#105 to #110), all into `feature/0005-a-smaller-bundle`. Slices 1 and 3 were built in parallel; the rest in order.
- **Each slice had one review and one fix pass.** None needed a second round.

  | Slice | Findings | Sent to the builder |
  |---|---|---|
  | 1 | 6 | 5 |
  | 2 | 3 | 3 |
  | 3 | 7 | 5 |
  | 4 | 10 | 10, plus the audit cuts from the reviewer's notes |
  | 5 | 1 | 1 |

- **Words** (all six `SKILL.md` files): 6,146 before, 5,148 after. `build-slice` went from 2,197 to 1,625.

## What went wrong

- **A merge-conflict resolution dropped most of a doc.** Slice 3's builder resolved a one-hunk conflict in `docs/ARCHITECTURE.md` by taking one side's whole file. The file went from 2,241 words to 374, losing Runtime, Distribution and External services. Neither review saw it: both ran before the merge. It came to light only when slice 4's builder said the doc had no Runtime section. PR #109 restored it by a three-way merge (one line differs from the version before the damage, the intended `brain` change), checked by the orchestrator. ADR 0008 has nobody look at what a builder changes after its review, merges included.
- **The word target was a guess.** The plan aimed for 3,100 words across the three main skills; the audit reached 3,819 without cutting a rule that has evidence. Slice 4's first audit was timid: 2,711 words for its two skills. The reviewer's notes then found ten kept rules whose cited source didn't show a need, plus about 350 words of rewording that kept the behaviour.
- **`commit.draft()` defaulted to the orchestrator's checkout**, not the builder's worktree. Builders had to pass `repo` explicitly.

## Changes made afterwards

None yet. Candidates for the owner:
- A builder resolves a conflict hunk by hunk, never one side's whole file, and checks each conflicted file's diff against the target before pushing.
- Whether to accept the word counts or drop a rule that has evidence behind it.
