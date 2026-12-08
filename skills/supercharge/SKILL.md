---
name: supercharge
description: Plans a feature from a request. Use when the human runs /supercharge or asks to plan a feature, a change or a fix. Sets the project's docs up on first use, writes a spec cut into slices and opens one issue. Makes a tiny change itself.
---

# supercharge

Turn the request into a plan the human approves. Write no code, except for a tiny change.

## Settings

A `## Supercharge` block in `AGENTS.md`:

```yaml
issues: github    # github, another tracker, or none
docs: docs        # folder for the docs, specs and ADRs
ci_budget: 5m    # how long CI may take
```

`docs/` below means that folder. A missing key takes the value above. No block, or the docs need a refresh? Follow `setup.md` beside this file.

## Tiny change

Small, obvious and low-risk? Skip the plan. Make the change here, tests first, with no spec, issue or subagents. Update any doc it makes untrue, open a PR, and stop for the human's `go`; then merge it and delete the branch.

## Plan

1. **Spec.** Write `docs/features/NNNN-short-slug.md` from `spec-template.md`: why, what changes, acceptance criteria someone can observe, out of scope. Say what and why, and only what was asked; the how is the builder's.
2. **Slices.** Cut it into vertical slices: each works end to end and shows something, and has its own acceptance criteria. Cut as few as the work allows: each costs a builder and a review, so none too small to be worth that, and none too big for one review. Prefer the cut that lets slices be built in parallel, and mark which can.
3. **ADRs.** A hard-to-reverse decision gets `docs/adr/NNNN-short-slug.md`: status, context, decision, consequences. It is `proposed` until the human signs off. An accepted ADR is never edited, only superseded by a new one.
4. **Stop.** Show the human the plan, the ADRs and your questions in one message, each question with your default. Say what to check and what `go` does.
5. **On `go`.** Commit the spec and ADRs to a new branch `feature/NNNN-short-slug` and push it. Open one issue from `issue-template.md`, short and written for a human, and tell the human to start it in a fresh session. With `issues: none`, the slice checklist stays in the spec instead, and the human runs `/drive-feature` with the spec's path and branch.

## Rules

- What the human wrote is binding.
- Ask when a wrong guess would record wrong data or be hard to undo. Otherwise decide, and write the assumption in the spec.
- With the `brain` skill installed, search it before you ask or assume.
