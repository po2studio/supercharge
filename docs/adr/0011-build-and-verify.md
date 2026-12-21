# 0011: Separate independent verification from who builds

Status: accepted

## Context
[ADR 0010](0010-swarm-feature.md) moved verification from slices to the whole feature. The orchestrator still can't implement or inspect a diff. That protects its context and keeps substantial work on builders, but even a small edit requires a handoff. The one-fix rule limits churn at the cost of leaving repairs without independent review.

[ADR 0008](0008-one-review-one-fix-pass.md) records four fix rounds on one slice and three on another. Checking only what a fix touched didn't by itself prevent speculative findings. Moving review to the integrated feature reduces the number of reviews, not the risk of an endless argument.

## Decision
Keep planning, orchestration and building as distinct skills. A session can perform more than one role. The orchestrator owns speed, cost and maintainability. It may read code and diffs and implement directly under the builder's discipline, preferring builders for substantial work. Independent verification is mandatory for planned features regardless of who wrote the code.

Start with a thorough review and acceptance check of the integrated feature. Follow concrete failures and fixes through to resolution, rechecking affected behaviour rather than reopening unchanged work. The orchestrator settles disputes. Stop when no actionable problem remains or a genuine blocker prevents further progress; disclose gaps. Neither an arbitrary round count nor a new opinion is a reason to call the work done or start again.

This supersedes [ADR 0009](0009-the-core-three-skills-by-role.md) and [ADR 0010](0010-swarm-feature.md) only on mandatory delegation, diff access and the one-fix ceiling. The existing tiny-change shortcut and human approval points stand.

## Consequences
A small planned feature may avoid a worktree and handoff. The lead session can consume more expensive tokens, and real defects can require more verification. There is no promise of a cheaper run. Direct work must remain resumable and subject to the same independent checks as delegated work.
