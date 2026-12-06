---
name: supercharge
description: Start new work in a project. Use for any change requested in a project whose AGENTS.md has a `## Supercharge` block, or when the human runs /supercharge, for an idea, a bug, a change or a feature. Sets the project up on first use, brainstorms when the direction is open, triages and plans new work, and hands planned work to drive-feature or build-slice.
---

# supercharge

Take any request to its right next step, and turn new work into something an agent can build and a human can check. Only route and plan: don't write code.

`docs/` here means the folder set by `docs` in `AGENTS.md` (default `docs`).

## Route the request

Read `AGENTS.md`, then say which route you chose:
- **Not set up** (no `## Supercharge` block): if the human ran `/supercharge` or asked for setup, run `living-docs` yourself on its defaults, so its questions and docs go to the human in one stop; on `go`, go on with the request. Otherwise set nothing up.
- **Direction open, or the human asks to explore:** brainstorm until they settle it: options, tradeoffs, what you'd pick. Write nothing and create no issues before then; then triage what they settled. "Not now" writes nothing.
- **New work:** triage and plan it, below.
- **Planned work** (an issue, a feature doc, "build feature 3, two at a time"): hand a feature, or a slice without an issue, to `drive-feature`, and a ticket or slice issue to `build-slice`, with the human's words.
- **Drifted docs:** run `living-docs` yourself.

A missing config key is asked for in the request's batch, as `living-docs` says.

## Triage first

Triage and plan each unrelated change in a request on its own. Choose the lightest safe route and say which:
- **direct:** small, low-risk and obvious. No issue and no planning stop: `build-slice` builds it from the request and one to three acceptance criteria you write.
- **ticket:** one slice. A single issue with acceptance criteria.
- **feature:** anything bigger, or touching money, auth, deleting data, the data model, or a new external service.

A request about a shipped feature is new work: don't reopen it.

Then ask: **does this change the architecture?** A new component, storage, service or deployment shape, or a change across the codebase (auth, background jobs). If so, decide it before slicing, in ADRs (`adr` skill) and `docs/ARCHITECTURE.md`, and make the first slice a thin end-to-end path through the new structure.

## The feature doc

`docs/features/NNNN-short-slug.md`. Describe what and why; leave the how to the builder. Cover:
- **why:** the problem and who has it
- **deliverables:** each appears in some slice's "touches"
- **acceptance criteria:** what someone can observe; files and modules only under a slice's touches. Mark any guarantee that rests on third-party behaviour nobody has run (SDK internals, provider billing, platform limits), and promise here only the form that can be checked, saying what would strengthen it, so no `spec` stop approves more
- **core flows** in `docs/PRODUCT.md` it adds or changes, or none
- **out of scope**
- **risk:** the project's `risk` unless the feature needs another; then name it, with the reason
- **slices** (below), ticked off only with no issue tracker
- **assumptions and decisions:** link owner decisions in PRODUCT.md or an ADR; don't repeat them
- **status:** `planned` or `shipped`

## Slices

- Each slice is vertical: it works end to end and delivers something observable.
- A marked guarantee gets a spike in slice 1 with a stated fallback, or stays the weaker form.
- Settle in the feature doc any rule several slices share (how a value is parsed, shown or checked), asking as below, so parallel slices don't each invent their own.
- Of two equally vertical cuts, take the one that lets more slices be built together; never make a slice a layer (only the schema, only the API) to free up another.
- With a core flow added or changed and no end-to-end harness (as `build-slice` defines it), the first slice touching a core flow sets it up and records how to run it in `AGENTS.md`: put that in its criteria.
- Each slice has its own acceptance criteria, risks, dependencies and touches (screens, tables, modules, rules).
- Show which slices can be built together: no dependency and no screen, table or module in common. A settled shared rule is fine: "1 first; then 2, 3 and 4 together."

## Issues

Create issues with `gh` (omp's `github` tool can't). Use `docs/issue-template.md` if the project has one, else `issue-template.md` beside this skill. Whatever it says, the body starts with the command that builds it (`/drive-feature <its URL>` for a feature, `/build-slice <its URL>` for a ticket; edit the URL in once the issue exists), a ticket has observable acceptance criteria, and a feature issue has the slice checklist and a link to its feature doc, copying no deliverables or criteria. Titles state the outcome, with no number or "Feature"/"slice" prefix.
- **Feature:** one issue labelled `feature` and `ready-for-agent`.
- **Ticket:** one issue labelled only `ready-for-agent`.

With no issue tracker, list the slices as a checklist in the feature doc.

Once the plan is final (after `go` at any `spec` or `plan` stop), create the issues. For a feature, link the issue in the doc, then put the doc and any ADRs on `main` through a PR of their own and merge it once checks pass, so a session started from an issue finds them; `merge` in `approve` doesn't hold it. With no GitHub remote, commit them to `main`.

## Working with the human

- What the human wrote is binding; fill only the gaps.
- Ask about business rules the docs don't settle (what gets recorded, money, who can do what, what users see) only as far as `risk` says, the feature's own where its doc sets one: `low`, when you can't go on without an answer; `medium`, where a wrong guess records wrong data or is hard to undo; `high`, any rule that isn't written down. Never guess silently: whatever you don't ask goes in the doc as an assumption.
- With `brain` installed, follow its "Before asking" and "Update step"; if its binary isn't cached, say once per request, in the first message the human gets anyway (never add one), that search is off and `/brain` turns it on; never ask for or wait on the download.
- Decide technical questions yourself and record them in the doc. Architecture, and anything that commits outside the codebase (a new service, cost, data leaving the system), goes in a `proposed` ADR, and accepting it is one of the questions in the batch.
- Ask in one batch, each question with your default; `go` accepts them all. A brainstorm is the exception. If `approve` includes `spec` or `plan`, put the questions in that stop instead of stopping twice.
- Read `approve` from `AGENTS.md` when you get there; the human may have changed it. With `spec`, stop once the deliverables and acceptance criteria are written, before slicing. With `plan`, stop once the slices are planned, before building. At a stop, say exactly what to do, what to check, and what happens after ("reply `go` and I'll …").
- A ticket is built by `build-slice`, given the issue URL, as for the direct route (`build-slice`, "Starting a builder"). A feature isn't: once its doc is on `main`, end the session with a stop that gives each feature issue and says to start it from your ADE (or `/drive-feature <its URL>`; with no tracker, its feature doc) in a fresh session.
