# 0010: Divide work at build time and verify the integrated feature

Status: accepted. Supersedes [ADR 0009](0009-the-core-three-skills-by-role.md) on the orchestrator's name, when work merges into the feature branch and the scope of review. Its other decisions stand.

## Context
A slice currently serves as a unit of user value, a builder's assignment and the scope of a review. The [earlier comparisons](../features/0006-the-core.md#assumptions) showed the cost of repeated build and review rounds. They didn't establish that every assignment needs to work end to end. The human approves and tests one feature.

## Decision
`supercharge` records the outcome and acceptance criteria. `swarm-feature` replaces `drive-feature` and divides the work to minimize time to a finished, maintainable feature. It can revise assignments without changing the approved outcome. It keeps progress on the feature issue, or in the spec without a tracker, so resuming doesn't depend on the session.

`build-slice` tests and merges its part into the feature branch before review. The orchestrator delegates one review of the integrated change and one independent check of the user outcomes in parallel. Builders fix findings once and failed checks are repeated before handover. Verification stays part of orchestration, not a fourth workflow skill.

## Consequences
Builders can work on components that aren't useful alone. The reviewer can see duplication across assignments and the tester can catch failures where the parts meet. The feature branch can contain unreviewed work; a merged slice records progress, not readiness to ship. The final PR remains the human's approval point. Existing start commands need the new skill name.
