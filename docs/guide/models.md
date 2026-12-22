# Models

The [README](../../README.md#model-stacks) has six ready-made stacks. This page says what each job needs, how to choose and what the models cost.

## The jobs

- **Planning and orchestrating** (`supercharge`, `swarm-feature`): judgement about the business, which questions to ask and when to delegate.
- **Building** (`build-slice`): technical judgement, whether the session builds directly or hands work to builders.
- **Reviewing** (a fresh subagent): review the integrated feature, then any repairs and their impact. Use a different model from the implementer where available, ideally from a different company.
- **Acceptance testing** (another fresh subagent): in parallel with review, try the feature as a user, report evidence or gaps for each criterion and repeat failed and affected checks after repairs.

## Roles in omp

The skills name roles, and in omp the orchestrator picks the agent (`task` for a builder or tester, `reviewer` for a reviewer), never the model: omp's model roles set each agent's model. The session (planning and orchestrating) runs on `default`, builders and testers on `task`, the reviewer on `slow`, and small jobs (session titles) on `smol`. Set them in `~/.omp/agent/config.yml` and check with `omp config get modelRoles`.

Direct work stays on `default`. Without `task`, builders run on `default`; without `smol`, so do the small jobs. Where possible, choose a `slow` model different from both `task` and `default`. In the Anthropic, OpenAI, Google and Meta stacks, `slow` matches `default`: a fresh agent reviews direct work, but on the same model. Mixed puts everything but the reviewer on a ChatGPT subscription. On subscriptions, compare quota use rather than API prices.

Model IDs take the provider prefix omp needs: `anthropic/`, `openai-codex/` (a ChatGPT subscription; use `openai/` with an API key), `google/`, and `openrouter/` for models reached through OpenRouter. The stacks use the IDs in omp's model list on 2026-12-22.

Version numbers are spelled the provider's way: `anthropic/` IDs use dashes (`anthropic/claude-sonnet-5-6`), while `openai-codex/` and `openrouter/` IDs use dots (`openai-codex/gpt-6.2-sol`, `openrouter/anthropic/claude-sonnet-5.6`). An ID must match omp's list exactly, and `omp config get modelRoles` only shows what you typed: look each one up with `omp models find`, for example `omp models find sonnet-5`.

## In an ADE

An ADE such as Orca can start a builder, tester or reviewer as a session of its own, in its own workspace, instead of as a subagent. That session runs on `default`, whatever `task` and `slow` say: omp gives those to its own subagents only. So `swarm-feature` has the orchestrator pass the role's model when it starts one. In Orca that is `--model @task` for a builder or tester and `--model @slow` for a reviewer, and `orca orchestration worker-list` shows the model each worker runs on.

Orca has no model setting for this: the model is chosen at each launch, and a launch that names none takes `default`.

## In Claude Code

There are no model roles: the session runs on the model you pick (`/model`), and it picks each subagent's model when it starts one. The skills ask for a reviewer on a different model from whoever implemented the change where possible. To fix the models, say so in your project's `AGENTS.md`, for example "Builders run on `sonnet`, reviewers on `opus`": that is the Anthropic stack, on those aliases rather than the exact versions the README names. A reviewer from a different company is omp-only.

## Prices

Per million tokens, input / output, from omp's model list on 2026-12-22. Prices change; check yours.

| Model | In / out |
|---|---|
| Claude Opus 5.6 | $4 / $20 |
| Claude Sonnet 5.6 | $2 / $10 |
| Claude Haiku 5.5 | $0.10 / $0.50 |
| GPT-6.3 Astra | $8 / $40 |
| GPT-6.2 Sol | $2 / $10 |
| GPT-6 Luna | $0.10 / $0.50 |
| Gemini 4 Carbon | $4 / $20 |
| Gemini 4 Neon | $3 / $15 |
| Gemini Helium | $1.50 / $7.50 |
| Muse Wonder | $4 / $20 |
| Muse Spark 1.3 | $1.25 / $4.25 |
| Muse Ember 1.1 | $0.07 / $0.35 |
| Kimi K3.1 Pro | $0.23 / $8.99 |
| GLM-5.4 | $1.40 / $4.40 |
| Qwen4-Max | $1.43 / $4.28 |
| DeepSeek V4.1 Flash 1214 | $0.034 / $0.46 |

Claude Fable 5.2 (`anthropic/claude-fable-5-2`, $8 / $40) costs twice as much per token as Opus 5.6. The Anthropic stack uses Opus for the session. Left out on purpose: Mythos 5.2 (vetted organisations only), and Muse Wonder Full (needs a subscription; Muse Wonder is API-only).

## How to choose

- **Plan with a strong model.** Cheap models plan badly: they fill business gaps with silent defaults and state unchecked facts.
- **Compare the cost of a finished feature.** A small edit in the session can save a handoff and the tokens a builder would spend reading the same context. For substantial work, a builder with lower token prices can save more, and independent builders can work in parallel. Count repairs and rechecks too: a lower price per token doesn't guarantee a cheaper feature.
- **Reasoning effort:** start with the default. Raise it for a particularly difficult task, not for the whole stack.
- **The smallest tiers** (Haiku, GPT Luna, Muse Ember, the Flash models) are probably too small for building; they suit `smol`.
- **Lower input price:** the Alternatives stack's builder, GLM-5.4, costs about 18 times as much as GLM-5.3 on input. For the lower rate, set `task` to `openrouter/z-ai/glm-5.3`.
