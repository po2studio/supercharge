<div align="center">

# Supercharge

**One line in, tested code merged.** A skill bundle for [omp](https://github.com/can1357/oh-my-pi) and [Claude Code](https://code.claude.com).

[![check](https://github.com/po2studio/supercharge/actions/workflows/check.yml/badge.svg)](https://github.com/po2studio/supercharge/actions/workflows/check.yml)
![omp](https://img.shields.io/badge/omp-ready-6f42c1)
![Claude Code](https://img.shields.io/badge/Claude%20Code-ready-d97757)
[![MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

</div>

```text
you     /supercharge export a month's receipts as a CSV

agent   Spec 0004 ready. Reply go to build here.
        Amounts in the receipt's currency or converted? [receipt's]

you     go

agent   Issue #41 opened. Building now.

agent   Built tests first. The reviewer caught a quoting bug.
        Fix reviewed, CSV export retested in the browser.
        PR #45: the dev server is running with sample data,
        testing steps and a login below.
        Reply go to merge.

you     go
```

## What it is

Three skills that take a request from one line to tested code in one PR. Left alone, a strong agent builds what you asked and tells you afterwards what it decided. With these skills:

- **It asks only what matters.** If a wrong guess could cause real harm, record wrong data or be hard to undo, you get a question with a default. The agent writes down other assumptions.
- **You approve the outcome, not the staffing.** The session can build directly or delegate, tests first either way. Two fresh agents review the whole change and try every acceptance criterion in parallel. They check fixes and affected flows too.
- **You get something to test.** One PR, with numbered steps, sample data and a login.
- **The project remembers.** Docs and ADRs are kept true, so the next session knows why things are the way they are.

The skills guide how the agent works, not how it does the work, so they assume a strong model. You can read them in one sitting.

## Install

```sh
npx skills add po2studio/supercharge -g -a pi            # omp
npx skills add po2studio/supercharge -g -a claude-code   # Claude Code
```

That's the whole install: no plugin, settings or hooks, and nothing beyond `git` and `gh`. Leave out `-g` for one project only; update with `npx skills update -g`. Claude Code needs v2.1.283 or later. The [brain](#the-brain) is optional: skip it and nothing else changes. Pick your [model stack](#model-stacks) next.

## Use

Run `/supercharge <request>`. On first use, check the `AGENTS.md` and docs it writes. Then:

1. **Plan.** Check the plan and questions. `go` publishes each spec and opens its issue unless `issues: none`.
2. **Build.** One feature starts here automatically. For several, run each supplied command in a fresh session.
3. **Test.** One PR to try. `go` merges it.

Every stop says what to check and what `go` does. A tiny change skips the plan. See the [usage guide](docs/guide/usage.md).

## How it works

```mermaid
flowchart LR
    A["Your request"] --> B["Plan<br>approve the outcome"]
    B --> C["Build here or delegate<br>tests first"]
    C --> D["Code review"] & T["Acceptance testing"]
    D & T --> R["Fix and recheck<br>as needed"]
    R --> E["One PR<br>you test"]
    E --> F["Your go"]
```

## Model stacks

Pick a stack, then paste its roles into `~/.omp/agent/config.yml`. The default, Mixed, is ChatGPT with Claude reviewing:

```yaml
modelRoles:
  default: openai-codex/gpt-6.3-astra     # plans, drives and builds directly
  task: openai-codex/gpt-6.2-sol          # delegated builds and testing
  slow: anthropic/claude-opus-5-6         # reviews
  smol: openai-codex/gpt-6-luna           # session titles
```

| Stack | `default` session | `task` builders and testers | `slow` reviews | `smol` small jobs |
|---|---|---|---|---|
| **Mixed** (default) | GPT-6.3 Astra | GPT-6.2 Sol | Claude Opus 5.6 | GPT-6 Luna |
| **Anthropic** | Claude Opus 5.6 | Claude Sonnet 5.6 | Claude Opus 5.6 | Claude Haiku 5.5 |
| **OpenAI** | GPT-6.3 Astra | GPT-6.2 Sol | GPT-6.3 Astra | GPT-6 Luna |
| **Google** | Gemini 4 Carbon | Gemini 4 Neon | Gemini 4 Carbon | Gemini Helium |
| **Meta** | Muse Wonder | Muse Spark 1.3 | Muse Wonder | Muse Ember 1.1 |
| **Alternatives**, on OpenRouter | Kimi K3.1 Pro | GLM-5.4 | Qwen4-Max | DeepSeek V4.1 Flash 1214 |

<details>
<summary>The other five stacks, as config</summary>

```yaml
# Anthropic
modelRoles:
  default: anthropic/claude-opus-5-6
  task: anthropic/claude-sonnet-5-6
  slow: anthropic/claude-opus-5-6
  smol: anthropic/claude-haiku-5-5

# OpenAI
modelRoles:
  default: openai-codex/gpt-6.3-astra
  task: openai-codex/gpt-6.2-sol
  slow: openai-codex/gpt-6.3-astra
  smol: openai-codex/gpt-6-luna

# Google
modelRoles:
  default: google/gemini-4-carbon
  task: google/gemini-4-neon
  slow: google/gemini-4-carbon
  smol: google/gemini-helium

# Meta
modelRoles:
  default: openrouter/meta/muse-wonder
  task: openrouter/meta/muse-spark-1.3
  slow: openrouter/meta/muse-wonder
  smol: openrouter/meta/muse-ember-1.1

# Alternatives, on OpenRouter
modelRoles:
  default: openrouter/moonshotai/kimi-k3.1-pro
  task: openrouter/z-ai/glm-5.4
  slow: openrouter/qwen/qwen4-max
  smol: openrouter/deepseek/deepseek-v4.1-flash-1214
```

</details>

Check with `omp config get modelRoles`. `openai-codex/` is the ChatGPT subscription; with an API key use `openai/`.

Claude Code has no model roles: the session runs on the model you pick, and it picks its subagents' models unless your `AGENTS.md` names them. Prices: [models guide](docs/guide/models.md).

## The brain

Optional. `/brain <question>` answers from project docs and listed folders, citing files and dates. Brain 0.8.0 also supports listed GitHub repos without a manual checkout; the installed skill still pins 0.7.1. Search runs locally; no API key. It downloads one binary (176 MB) after you say `go`. With it cached, `swarm-feature` updates sources marked `update: true` after merging a planned feature. See the [brain guide](docs/guide/brain.md).

## More docs

- [Usage](docs/guide/usage.md): setup, planning, building, testing
- [Config](docs/guide/config.md): `issues`, `docs`, `ci_budget`
- [Models](docs/guide/models.md): the jobs, how to choose, prices
- [Brain](docs/guide/brain.md): setup, sources, updates, CLI
- [Security](docs/guide/security.md): reads, writes, install warnings

## Support

Using Supercharge at your company? We offer commercial support, extra tooling and managed spending for teams. Email [info@po2studio.com](mailto:info@po2studio.com).

## License

MIT. See [LICENSE](LICENSE). Made by [Saankofi](https://saankofi.com) and [PO2 Academy](https://www.po2academy.com).
