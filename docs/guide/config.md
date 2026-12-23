# Config

Three settings, in a YAML block in a `## Supercharge` section of the project's `AGENTS.md`. `supercharge` writes it the first time it runs in a project. A missing key takes its default.

```yaml
issues: github    # github, another tracker, or none
docs: docs        # folder for the docs, specs and ADRs
ci_budget: 5m     # how long CI may take
```

One more key is optional and never written by `supercharge`: `brain:`, the outside sources Brain reads beside the project's docs. Each entry names one `path:` or `github:` (GitHub.com `owner/repo`, supported by Brain 0.8.0, not pinned 0.7.1). See [Sources](brain.md#sources).

## `issues`

Where a feature's issue lives: `github`, another tracker your agent can reach, or `none`. With `none` the orchestrator records progress in the spec on the feature branch. One feature still starts on approval. For separate starts or to resume, use `/swarm-feature <spec path> <branch>`.

## `docs`

Where the docs, specs and ADRs live; every `docs/` path in the skills means this folder. Leave it as `docs` unless `docs/` already has another job, such as a published docs site; then use something like `docs/supercharge`. `AGENTS.md` always stays at the repo root.

## `ci_budget`

How long CI may take. When the CI of a feature's PR takes longer, the agent opens an issue to speed it up, unless one is open already.

## What isn't a setting

The stops are fixed: you check the docs at setup, approve the plan and its ADRs, and test the final PR. Otherwise the agent stops only when it needs your answer. There is no risk level: it asks where a wrong guess could cause real harm, record wrong data or be hard to undo, and decides the rest. A block written by an earlier version may still have `risk` or `approve`: they are ignored, and you can delete them. It has no `issues` key either, which takes its default, `github`.
