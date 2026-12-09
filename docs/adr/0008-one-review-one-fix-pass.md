# 0008: One review and one fix pass per slice

Status: superseded by [0009](0009-the-core-three-skills-by-role.md)

## Context

[ADR 0007](0007-the-session-decides-which-findings-get-fixed.md) moved the choice of findings to fix to the orchestrator, which holds the plan. It kept two things that turned out to make a loop: a second review that checked whether each fix held *and whether it broke what it touched*, and three `risk` tiers for what gets fixed, with "reachable" read as any state the code can reach. In [run 2026-12-06](https://github.com/po2studio/supercharge/blob/36eee07a67ca0f7e0c63fc47e3ce96835f0cfa04/runs/2026-12-06-supercharge-agents-feature-1.md), slice 1 took one review and four fix rounds, and slice 2 one review and three. Each fix was new code, each fix check found new corners in it, and the three-fix stop counts per finding, so nothing bounded the total. Many findings were contrived: a crash inside a millisecond window, an owner hand-writing YAML type tags. The first real project ([run 2026-10-22](https://github.com/po2studio/supercharge/blob/36eee07a67ca0f7e0c63fc47e3ce96835f0cfa04/runs/2026-10-22-first-real-project.md)) shipped on a one-line review rule. Owner settled this on 2026-12-06.

## Decision

- **One review per slice.** As in 0007, the orchestrator starts it once the builder reports the slice built, its PR open and CI green: a fresh reviewer, not a fork, on a different model from the builder. It takes back findings, never the diff.
- **One rule decides what the builder is sent, the same at every `risk`:** a finding that breaks an acceptance criterion, a written rule (`AGENTS.md`, PRODUCT, ARCHITECTURE, an ADR, the feature doc) or a doc the diff made untrue; or one that, in normal use or after an ordinary failure (a crash, a restart, a network error), records wrong data, loses data or stops a user finishing a core flow. A path that needs a rare timing window, unusual hand edits or data that doesn't exist yet is a note.
- **One fix pass.** The builder fixes what it is sent, or says why a finding is wrong; the orchestrator decides once. The review has passed once the fixes are pushed and CI is green (with no GitHub remote, the checks in `AGENTS.md` pass). No second reviewer. A fix that can't get CI green in three tries stops for the human.
- **`risk` sets how readily agents ask about business rules and how many edge-case tests a builder writes,** not which findings get fixed. A feature doc's `risk` overrides the project's for that feature.
- **Findings not sent, and the notes, are listed with their reasons** in the stop or the report, as before.

## Alternatives

- Label each finding realistic or contrived: a second classification on top of "how to see it", which every finding already gives.
- One review and one fix check: a second reviewer still finds new corners in the fixes.
- Keep the `risk` tiers: at `medium`, "reachable" was read as any state the code can reach.
- The builder decides: a cheaper builder does whatever the reviewer says, which is why 0007 moved the choice.

## Consequences

A slice gets at most one review and one fix pass. Nobody rereads a fix: the tests and CI catch what they cover, and the human sees the rest at the `merge` stop, with the unsent findings listed.
