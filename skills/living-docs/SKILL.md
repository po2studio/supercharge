---
name: living-docs
description: Create or refresh a project's living docs. Writes AGENTS.md plus docs/BUSINESS, PRODUCT, ARCHITECTURE and DESIGN. Use at the start of a project, when docs have drifted from the code, or when a fresh agent would lack the context to work well.
---

# living-docs

Give any agent arriving cold what it needs to work well, in as few words as possible.

Only write docs: don't plan or build. It needs judgement, so run it in the session on the planning model, never in a builder subagent. With `brain` installed, follow its "Before asking" and "Update step", and with a `brain:` source listed write no new `docs/BUSINESS.md` (an existing one stays): that context lives in the brain.

## The docs

`AGENTS.md` stays at the repo root. The others live in the folder `docs` sets in the config block (default `docs/`, assumed below). When `docs` isn't set and `docs/` already has another job, such as a published docs site, offer another folder, such as `docs/supercharge`, as the default. Docs not where `docs` says move there, with their links fixed.

- `AGENTS.md`: the entry point. How to run, test, lint and format; conventions that aren't obvious from the code; the `## Supercharge` config block; a short "How to review" for what a human can try (the preview URL pattern or the local run command with sample data, and how a test login is made, never the credentials); links to the docs below. Beyond these, no repo map and nothing the README or linked docs state. Keep it short.
- `CLAUDE.md`: only if the project has one, with a line `@AGENTS.md` instead of copied content (so Claude Code loads it).
- `docs/BUSINESS.md`, optional: the business, who uses it and why, the domain rules that matter. Leave it out with no business context.
- `docs/PRODUCT.md`: what the product does **today**, its users, core flows, domain rules. What users see, not the numbers and mechanics behind it.
- `docs/ARCHITECTURE.md`: how it's built **today**: components, data, external services, key constraints. Say which external services have a fake and whether it runs offline on them (`build-slice` requires both); if not, say so.
- `docs/DESIGN.md`, optional: visual design (tokens, components, tone) for a UI worth keeping consistent.

## How to work

- Docs describe current truth. Plans and history belong elsewhere (features, ADRs, git).
- Derive from the code and existing docs first. Where they disagree, believe the code and flag the gap.
- Ask the human only what you can't find out: business context and rules, intent, architecture direction, third parties. Decide technical details yourself. Ask in one batch, each question with a suggested default.
- A `shipped` feature doc is history: don't update it; PRODUCT, ARCHITECTURE and ADRs win where it disagrees.
- What the human wrote or approved is binding: refine the wording, not the meaning.
- Check accepted ADRs against the code too. One that no longer holds is superseded by a new ADR, or flagged.
- Check facts about outside services (model IDs, API versions, prices) against the service itself, not memory or search results.
- Prefer short and accurate over complete. Describe what exists or was asked for, not what's missing.

## Config block (in AGENTS.md)

Ask for every missing key in your one batch, each with its default and one line on what it does, and write the answers; `go` writes the defaults. Don't ask about keys already set.

```yaml
risk: medium                 # low | medium | high: how costly a mistake would be
approve: [plan, merge]       # spec | plan | slice | merge: wait for the human at these points
ci_budget: 5m                # how long CI may take
docs: docs                   # folder for the docs, ADRs and feature docs
```
