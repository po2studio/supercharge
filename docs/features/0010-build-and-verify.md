# 0010: Build where it pays and verify what ships

Issue: [#126](https://github.com/po2studio/supercharge/issues/126)

## Why
The person approving a feature wants maintainable code quickly, without paying for unnecessary handoffs or for a premium session to do every edit. Today the orchestrator can't build or read a diff, even to settle a dispute. After the one allowed fix pass, a fix can break a previously passing flow without an independent check.

## What changes
Keep three skills, not three mandatory sessions. `supercharge` plans the outcome. `swarm-feature` owns delivery and can build all, some or none of it. `build-slice` sets the same engineering standard wherever the work runs. Independent review and acceptance testing follow the integrated feature through repairs.

## Acceptance criteria
1. The planner challenges questionable assumptions, respects the human's decisions and uses project knowledge before asking. Ask with defaults when a wrong guess risks material harm, wrong data or a hard-to-reverse decision. Otherwise document the assumption. Keep the spec proportional to the request; the human approves the outcome, not staffing.
2. The orchestrator can inspect code and diffs. Prefer builders for substantial implementation; build directly where delegation would cost more than it saves. Independent work can proceed in parallel. No size threshold, new route or human staffing decision.
3. Whoever implements or fixes code follows `build-slice`: for behaviour changes, write a test, see it fail for the right reason, make it pass, then simplify if needed, keeping tests green. Setup, security and relevant checks apply equally. Delegates still work in their own worktrees and merge and report. Direct work needs no self-handoff or self-merge.
4. Direct and delegated work both count as integrated only once on the feature branch. The orchestrator's single progress record supports resuming either, including pending verification and fixes, with or without an issue. A planned feature built entirely here still gets independent verification. The existing tiny-change shortcut still skips planning and subagents.
5. Two fresh agents start in parallel on the same integrated revision with the approved spec, including its intent and criteria. Neither edits code. The reviewer, on a different model from the implementer where available, checks the whole diff for concrete correctness, security and maintainability problems. The tester exercises the intended flow as a user, in a browser for web UI, with evidence or a gap and reason for every criterion.
6. No findings means no extra round. After repairs the reviewer checks the fixes and their impact; the tester repeats failed and affected checks, including previously passing flows. Reuse both agents where possible. A real regression triggers another repair and check; a rewrite can warrant full verification again. No fixed round cap, routine re-review of unchanged work or speculative polish. The orchestrator settles disputes on evidence. Report genuine blockers, unresolved findings and unverified behaviour with reasons, never as passes.
7. Preserve [kickoff](0008-feature-kickoff.md), the existing approval stops and one PR with a runnable handover where applicable. Update only docs made untrue, including changes built directly. The README, product and architecture docs and relevant guides agree with the skills. The models guide explains the cost tradeoff without promising a particular model is always cheaper per delivered feature.
8. Stay within existing skill budgets and naming rules. `python3 scripts/check.py` and `python3 -m unittest scripts/test_check.py` pass. Independently review the instructions against these criteria; no synthetic skill run.

## Out of scope
Combining skills, new commands, settings or roles, changing model stacks, automated routing, cost benchmarks and per-slice reviews. No new documentation layer.

## Assumptions
- [ADR 0011](../adr/0011-build-and-verify.md) changes who can implement and how repairs are verified. The approved spec, not a competing copy of the original request, is authoritative.
- Speed and cost are goals, not hard limits. Keep model and price advice in the guide, not the skills. A new finding needs concrete impact; repeating a settled objection isn't new evidence.
