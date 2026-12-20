# Models

The [README](../../README.md#model-stacks) has six ready-made stacks. This page says what each job needs, how to choose and what the models cost.

## The jobs

- **Planning and orchestrating** (`supercharge`, `swarm-feature`): judgement about the business, such as which questions to ask, safe defaults, and checking facts. It uses fewer tokens than building, so a strong model pays off here.
- **Building** (`build-slice`): good technical judgement. It uses most of the tokens, so this is where a cheaper model pays off.
- **Reviewing** (a fresh subagent): one independent review of the integrated feature. A different model from the builders where your harness has one, ideally from a different company.
- **Acceptance testing** (another fresh subagent): in parallel with review, try the feature as a user and report evidence for each criterion.

## Roles in omp

The skills name roles, and in omp the orchestrator picks the agent (`task` for a builder or tester, `reviewer` for a reviewer), never the model: omp's model roles set each agent's model. The session (planning and orchestrating) runs on `default`, builders and testers on `task`, the reviewer on `slow`, and small jobs (session titles) on `smol`. Set them in `~/.omp/agent/config.yml` and check with `omp config get modelRoles`.

Without `task`, builders run on `default`; without `smol`, so do the small jobs, at the planning model's price. Keep `task` and `slow` different. On a subscription, choose by quota rather than price: a cheaper builder still saves most of it, because building uses most of the tokens. That is why Mixed puts everything but the reviewer on a ChatGPT subscription: reviewing uses few tokens, so a smaller Claude plan covers it.

Model IDs take the provider prefix omp needs: `anthropic/`, `openai-codex/` (a ChatGPT subscription; use `openai/` with an API key), `google/`, and `openrouter/` for models reached through OpenRouter. The stacks use the IDs in omp's model list on 2026-12-16.

Version numbers are spelled the provider's way: `anthropic/` IDs use dashes (`anthropic/claude-sonnet-5-5`), while `openai-codex/` and `openrouter/` IDs use dots (`openai-codex/gpt-6.2-sol`, `openrouter/anthropic/claude-sonnet-5.5`). An ID must match omp's list exactly, and `omp config get modelRoles` only shows what you typed: look each one up with `omp models find`, for example `omp models find sonnet-5`.

## In an ADE

An ADE such as Orca can start a builder, tester or reviewer as a session of its own, in its own workspace, instead of as a subagent. That session runs on `default`, whatever `task` and `slow` say: omp gives those to its own subagents only. So `swarm-feature` has the orchestrator pass the role's model when it starts one. In Orca that is `--model @task` for a builder or tester and `--model @slow` for a reviewer, and `orca orchestration worker-list` shows the model each worker runs on.

Orca has no model setting for this: the model is chosen at each launch, and a launch that names none takes `default`.

## In Claude Code

There are no model roles: the session runs on the model you pick (`/model`), and it picks each subagent's model when it starts one. The skills ask only for a reviewer on a different model from the builder where there is one. To fix the models, say so in your project's `AGENTS.md`, for example "Builders run on `sonnet`, reviewers on `opus`": that is the Anthropic stack, on those aliases rather than the exact versions the README names. A reviewer from a different company is omp-only.

## Prices

Per million tokens, input / output, from omp's model list on 2026-12-16. Prices change; check yours.

| Model | In / out |
|---|---|
| Claude Opus 5.5 | $4 / $20 |
| Claude Sonnet 5.5 | $2 / $10 |
| Claude Haiku 5.5 | $0.10 / $0.50 |
| GPT-6.3 Astra | $8 / $40 |
| GPT-6.2 Sol | $2 / $10 |
| GPT-6 Luna | $0.10 / $0.50 |
| Gemini 4 Carbon | $4 / $20 |
| Gemini 4 Neon | $3 / $15 |
| Gemini 4 Hydrogen | $1.50 / $7.50 |
| Muse Wonder | $4 / $20 |
| Muse Spark 1.3 | $1.25 / $4.25 |
| Muse Ember 1.1 | $0.07 / $0.35 |
| Kimi K3.1 Pro | $0.21 / $8.10 |
| GLM-5.4 | $1.40 / $4.40 |
| Qwen4-Max | $1.43 / $4.28 |
| DeepSeek V4.1 Flash | $0.05 / $0.48 |

Claude Fable 5.2 (`anthropic/claude-fable-5-2`, $8 / $40) is stronger than Opus, but the Anthropic stack plans on Opus: that session also orchestrates the build, which is mostly waiting and relaying, and Fable costs twice as much. Left out on purpose: Mythos 5.2 (vetted organisations only), and Muse Wonder Full (needs a subscription; Muse Wonder is API-only).

## How to choose

- **Plan with a strong model.** Cheap models plan badly: they fill business gaps with silent defaults and state unchecked facts.
- **Build with a cheaper one.** Building is most of the cost, and a mid-tier model builds well from a strong plan with an independent review behind it.
- **Reasoning effort:** start with the default. Raise it for a particularly difficult task, not for the whole stack.
- **The smallest tiers** (Haiku, GPT Luna, Muse Ember, the Flash models) are probably too small for building; they suit `smol`.
- **Cheaper still:** the Alternatives stack's builder, GLM-5.4, costs 20 times GLM-5.3 on input. To save more, set `task` to `openrouter/z-ai/glm-5.3`.
