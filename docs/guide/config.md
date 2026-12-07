# Config

Two settings, in a YAML block in a `## Supercharge` section of the project's `AGENTS.md`. `supercharge` writes it the first time it runs in a project.

```yaml
issues: github    # github, another tracker, or none
docs: docs        # folder for the docs, specs and ADRs
```

One more key is optional and never written by `supercharge`: `brain:`, the outside folders the [brain](brain.md) reads beside the project's docs. See [Sources](brain.md#sources).

## `issues`

Where a feature's issue lives: `github`, another tracker your agent can reach, or `none`. With `none` there is no issue: the slice checklist stays in the spec, and you start the build with `/drive-feature <spec>`.

## `docs`

Where the docs, specs and ADRs live; every `docs/` path in the skills means this folder. Leave it as `docs` unless `docs/` already has another job, such as a published docs site; then use something like `docs/supercharge`. `AGENTS.md` always stays at the repo root.

## What isn't a setting

The stops are fixed: you check the docs at setup, approve the plan and its ADRs, and test the final PR. Otherwise the agent stops only when it needs your answer. There is no risk level: it asks where a wrong guess would record wrong data or be hard to undo, and decides the rest. A block written by an earlier version may still have `risk`, `approve` or `ci_budget`: they are ignored, and you can delete them. It has no `issues` key either, and a missing key takes its default, here `github`.
