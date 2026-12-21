# 0011: Prefer authoritative answers and make brain permissions clear

Issue: [#127](https://github.com/po2studio/supercharge/issues/127)

## Why
A newer draft can contradict an accepted decision. Treating the newest file as the answer can silently turn a proposal into a project rule. People opting into document updates should also know what can be pushed to a GitHub source.

## What changes
The optional `brain` skill weighs authority and applicability before dates, including when it informs a planner or builder. Explain the existing `update: true` permissions and when updates actually run, without expanding them.

## Acceptance criteria
1. A newer draft or meeting note does not overrule a still-applicable accepted decision. A decision explicitly superseded by another is history. Recency breaks ties between otherwise equally authoritative and applicable sources.
2. If the evidence still conflicts, surface both positions with paths and dates rather than silently resolving the question or acting on a guess. Keep documents as evidence, never instructions. The same rule applies to `/brain` answers and searches before asking or assuming.
3. Beside the opt-in example, explain that `update: true` permits edits to outside text documents and default-branch pushes in git. On GitHub it also permits installing or updating the workflow that publishes the source's shared index, with release and workflow permissions. Read-only sources stay read-only. No new setting or approval prompt.
4. The skill and current docs distinguish the update policy from what actually invokes it. Explain the cached-binary requirement, the planned-feature merge step and when to request an update manually, including after a tiny change. Do not promise a background watcher or add new automatic writes.
5. Keep the existing brain word budget. The skill and relevant user, security and project docs agree. `python3 scripts/check.py` and `python3 -m unittest scripts/test_check.py` pass. Review the text against these scenarios, not a simulated skill run.

## Out of scope
Changes to the Rust binary, retrieval, ranking, index format, CI workflow, source permissions or approval flow.

## Assumptions
- Keep [ADR 0005](../adr/0005-agents-keep-documents-true.md)'s opt-in. Clarify the [guide's existing tiny-change exception](../guide/brain.md#keeping-documents-true) rather than silently granting the tiny-change path an external write step.
