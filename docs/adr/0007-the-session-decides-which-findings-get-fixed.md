# 0007: The session decides which review findings get fixed

Status: superseded by [0009](0009-the-core-three-skills-by-role.md)

## Context

The builder, the cheapest model, started the reviewer and was told to fix what it found. A thorough reviewer reports plausible things that aren't worth fixing: guards for states the code can't reach, real observations that aren't this slice's job. An outside benchmark ([cross-review, Oct 2026](https://cross-review.tlelabs.com/benchmark/)) found a GPT-family reviewer asked for changes on 48% of correct PRs, and 38-42% of the thorough reviewers' findings were not real. Nothing said what a finding was, and a re-review looked at everything again, so a slice grew. In [run 2026-11-22](https://github.com/po2studio/supercharge/blob/36eee07a67ca0f7e0c63fc47e3ce96835f0cfa04/runs/2026-11-22-brain-checks.md) a review asked for rename handling; the builder took the obvious fix, `git log --follow`, and it broke the immutability check. Owner settled the decision on 2026-12-06.

## Decision

- **The orchestrator starts the reviewer.** The orchestrator is the session, or `drive-feature` for its builders. The builder reports the slice built, with its PR open and CI green, and starts no reviewer. The reviewer is fresh, not a fork, on a different model from the builder (omp: the `reviewer` agent; Claude Code: `opus` for a `sonnet` builder, otherwise `sonnet`). With none available, the orchestrator stops and says so.
- **The orchestrator decides which findings the builder fixes.** It holds the plan, the criteria, the human's words and `risk`, on the strongest model. It knows the plan, not the code: it takes back findings, never the diff, and fixes nothing itself.
- **A finding names what it breaks:** an acceptance criterion, a written rule, a doc the diff made untrue, or behaviour on a state the code can reach; where; how to see it; and what happens then. Anything else is a note. "No findings" is a valid result.
- **`risk` is an input to the orchestrator's decision, not to the reviewer.** `low` fixes what breaks a criterion or a written rule; `medium` also a reachable defect that records wrong data, is hard to undo, or stops a user finishing a core flow; `high` any defect on a reachable state. A doc the diff made untrue is fixed at every level. This replaces "a stricter review" for higher risk.
- **The builder fixes what it is sent, or reports why a finding is wrong** and may argue; the orchestrator then decides. A finding that survives three fixes still stops for the human.
- **A second review gets the earlier findings and the fixes only:** does each fix hold, and did it break what it touched. Nothing is reviewed from scratch again.
- **Nothing merges, and no `slice` or `merge` stop is reached, before the review has passed.** The review pack shows the code as fixed. The builder, which used to merge into a feature branch itself, waits for the orchestrator's word.
- **Findings not fixed are listed with their reasons** in the stop or the report. No counts.

## Alternatives

- The builder decides what to fix: it is the cheaper model and defers to the reviewer.
- Give `risk` to the reviewer: "stricter" only raises noise.
- A full re-review after the fixes: it grows the slice. An outside study ([How many AI code reviews](https://edgelog.dev/blog/how-many-ai-code-reviews/)) found alternating review and fix gave no compliance gain while the code grew 24% to 152%.
- A second reviewer at `high`: no run of ours shows a need.
- Confidence scoring or a judge agent: machinery.

## Consequences

The strongest model spends a little of its context on a short list of findings instead of the builder spending a cheap model's on all of them. A review that finds nothing worth fixing costs no fix cycle. The orchestrator can be wrong about a finding it never saw the code for, so the reviewer's evidence and the builder's objection carry the truth of each.
