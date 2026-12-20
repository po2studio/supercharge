---
name: supercharge
description: Plans a feature from a request. Use when the human runs /supercharge or asks to plan a feature, a change or a fix. Sets up project docs and publishes approved plans. Makes a tiny change itself.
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

1. **Spec.** For each feature, write `docs/features/NNNN-short-slug.md` from `spec-template.md`: why, what changes, observable acceptance criteria, out of scope. Say only what was asked; the builder decides how.
2. **Slices.** One unless the work is much bigger than a small app: each extra slice costs a build, review and fix. Each slice works end to end with its own acceptance criteria; mark what can run in parallel.
3. **ADRs.** Record hard-to-reverse decisions in `docs/adr/NNNN-short-slug.md`: status, context, decision, consequences. Keep them `proposed` until sign-off. Supersede accepted ADRs, never edit them.
4. **Stop.** Show the plan, ADRs and questions with defaults in one message. Say what to check and whether `go` publishes and starts one feature here or only publishes several. Wait for approval.
5. **On `go`.** Commit and push each spec and its ADRs on its own new `feature/NNNN-short-slug` branch. Open one short, human-first issue per feature from `issue-template.md`. With `issues: none`, skip issues and keep each slice checklist in its spec.
6. **Kickoff.** For one spec, load and follow `drive-feature` in this session with its issue URL (or its spec path and branch without issues). For several, start none; give one `/drive-feature <issue URL>` or `/drive-feature <spec path> <branch>` per feature to run in its own fresh session.

## Rules

- What the human wrote is binding.
- Ask when a wrong guess would record wrong data or be hard to undo. Otherwise decide, and write the assumption in the spec.
- With the `brain` skill installed, search it before you ask or assume.
