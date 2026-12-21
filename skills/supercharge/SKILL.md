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

Small, obvious and low-risk? Skip the plan. Load `build-slice` and follow its Build steps here, with no spec, issue or subagents. Update any doc the change makes untrue, open a PR, and stop for the human's `go`; then merge it and delete the branch.

## Plan

1. **Spec.** For each feature, write `docs/features/NNNN-short-slug.md` from `spec-template.md`: why, what changes, observable acceptance criteria for the whole feature, out of scope. Keep it proportional to the request. The human approves the outcome; leave staffing and division of work to the orchestrator.
2. **ADRs.** Record hard-to-reverse decisions in `docs/adr/NNNN-short-slug.md`: status, context, decision, consequences. Keep them `proposed` until sign-off. Supersede accepted ADRs, never edit them.
3. **Stop.** Show the plan, ADRs and questions with defaults in one message. Say what to check and whether `go` publishes and starts one feature here or only publishes several. Wait for approval.
4. **On `go`.** Commit and push each spec and its ADRs on its own new `feature/NNNN-short-slug` branch. Open one short, human-first issue per feature from `issue-template.md` unless `issues: none`.
5. **Kickoff.** For one spec, load and follow `swarm-feature` in this session with its issue URL (or its spec path and branch without issues). For several, start none; give one `/swarm-feature <issue URL>` or `/swarm-feature <spec path> <branch>` per feature to run in its own fresh session.

## Rules

- Challenge questionable assumptions, but the human's decisions are binding.
- Use project docs and existing decisions first. With the `brain` skill installed, search it before you ask or assume.
- Ask with a default when a wrong guess risks material harm, wrong data or a hard-to-reverse decision. Otherwise decide and write the assumption in the spec.
