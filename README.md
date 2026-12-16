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

agent   Spec 0004, one slice.
        One question (default in brackets):
        amounts in the receipt's currency, or converted? [receipt's]

you     go

agent   Issue #41 opened. Start it in a fresh session.

        (in that session)

agent   Built tests first, each criterion checked in the browser,
        reviewed once by a different model: one finding, fixed.
        PR #45: the dev server is running with sample data,
        testing steps and a login below.
        Reply go to merge.

you     go
```

## What it is

Three skills that take a request from one line to tested code in one PR. Left alone, a strong agent builds what you asked and tells you afterwards what it decided. With these skills:

- **It asks only what matters.** A decision that would record wrong data or be hard to undo comes to you with the plan, before any code. Everything else it decides and writes down, so you don't answer twenty-five questions about details.
- **It checks its own work.** Built tests first, each acceptance criterion checked the way a user would, then reviewed by a different model where there is one.
- **You get something to test.** One PR, with numbered steps, sample data and a login.
- **The project remembers.** Docs and ADRs are kept true, so the next session knows why things are the way they are.

Each feature pays for a plan to approve, one review and a hand-over: small next to the build on anything bigger than a toy. It guides how the agent works, not how it does the work, so it assumes a strong model. You can read all of it in one sitting.

## Install

```sh
npx skills add po2studio/supercharge -g -a pi            # omp
npx skills add po2studio/supercharge -g -a claude-code   # Claude Code
```

That's the whole install: no plugin, settings or hooks, and nothing beyond `git` and `gh`. Leave out `-g` for one project only; update with `npx skills update -g`. Claude Code needs v2.1.283 or later. The [brain](#the-brain) is optional: skip it and nothing else changes. Pick your [model stack](#model-stacks) next.

## Use

Run `/supercharge <request>` in your project. The first time, it writes `AGENTS.md` and the docs for you to check. Then:

1. **Plan.** It stops with the plan and its questions. `go` opens one issue.
2. **Build.** Start the issue in a fresh session, or run `/drive-feature <issue URL>`.
3. **Test.** One PR to try. `go` merges it.

Every stop says what to check and what `go` does. A tiny change skips the plan. See the [usage guide](docs/guide/usage.md).

## How it works

```mermaid
flowchart LR
    A["Your request"] --> B["Plan<br>spec, slices,<br>your check"]
    B --> C["Build<br>a builder per slice,<br>tests first"]
    C --> D["Review<br>another model,<br>one fix pass"]
    D --> E["One PR<br>you test"]
    E --> F["Your go"]
```

## Model stacks

Pick a stack, then paste its roles into `~/.omp/agent/config.yml`. The default, Mixed, is ChatGPT with Claude reviewing:

```yaml
modelRoles:
  default: openai-codex/gpt-6.3-astra     # plans and drives
  task: openai-codex/gpt-6.2-sol          # builds
  slow: anthropic/claude-opus-5-5         # reviews
  smol: openai-codex/gpt-6-luna           # session titles
```

| Stack | `default` plans | `task` builds | `slow` reviews | `smol` small jobs |
|---|---|---|---|---|
| **Mixed** (default) | GPT-6.3 Astra | GPT-6.2 Sol | Claude Opus 5.5 | GPT-6 Luna |
| **Anthropic** | Claude Opus 5.5 | Claude Sonnet 5.5 | Claude Opus 5.5 | Claude Haiku 5.5 |
| **OpenAI** | GPT-6.3 Astra | GPT-6.2 Sol | GPT-6.3 Astra | GPT-6 Luna |
| **Google** | Gemini 4 Carbon | Gemini 4 Neon | Gemini 4 Carbon | Gemini 4 Hydrogen |
| **Meta** | Muse Wonder | Muse Spark 1.3 | Muse Wonder | Muse Ember 1.1 |
| **Alternatives**, on OpenRouter | Kimi K3.1 Pro | GLM-5.4 | Qwen4-Max | DeepSeek V4.1 Flash |

<details>
<summary>The other five stacks, as config</summary>

```yaml
# Anthropic
modelRoles:
  default: anthropic/claude-opus-5-5
  task: anthropic/claude-sonnet-5-5
  slow: anthropic/claude-opus-5-5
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
  smol: google/gemini-4-hydrogen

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
  smol: openrouter/deepseek/deepseek-v4.1-flash
```

</details>

Check with `omp config get modelRoles`. `openai-codex/` is the ChatGPT subscription; with an API key use `openai/`.

Claude Code has no model roles: the session runs on the model you pick, and it picks its subagents' models unless your `AGENTS.md` names them. Prices: [models guide](docs/guide/models.md).

## The brain

Optional. `/brain <question>` answers from your project's docs and any folders you list, citing files and dates. Everything is indexed and searched on your machine; no API key. It downloads one binary (176 MB) the first time, after you say `go`. With `update: true` on a source, agents also keep those documents true after each merge into `main`. See the [brain guide](docs/guide/brain.md).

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
