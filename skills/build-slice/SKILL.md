---
name: build-slice
description: Build one vertical slice to done. Tests first, a real end-to-end check, an independent review by a different model, a PR with green CI, and updated docs. Use for a ready-for-agent issue, a slice from a feature doc, or a change handed to it by supercharge or drive-feature.
---

# build-slice

Ship one slice so it's verifiably done and the docs still tell the truth.

Build only this slice; report anything else you notice. A feature's slice is built only when `drive-feature` runs you; otherwise say so, and stop.

`docs/` here means the folder set by `docs` in `AGENTS.md` (default `docs`). With no GitHub remote, a PR is a local branch and "CI green" is the checks in `AGENTS.md` passing.

## Starting a builder

If you're the session, not a subagent, hand this slice to a fresh builder subagent, not a fork (in omp a `task` subagent; in Claude Code, model `sonnet`), with its issue URL or feature-doc slice, and run this skill there. Relay its questions, `proposed` ADRs and stop to the human and the answers back; on `go`, merge and clean up as below.

Whoever starts a builder, the session or `drive-feature`, is its orchestrator. Once the builder reports the slice built, its PR open and CI green, start its one reviewer (the builder starts none): fresh, not a fork, on a different model from the builder, given the acceptance criteria, the PR (or the branch and checkout path) and the paths of the docs in the docs rule below, and told to fix nothing. In omp that's the `reviewer` agent; in Claude Code `opus` for a `sonnet` builder, otherwise `sonnet`. Tell it what goes to the builder: "a finding that breaks an acceptance criterion, a written rule (`AGENTS.md`, PRODUCT, ARCHITECTURE, an ADR, the feature doc) or a doc the diff made untrue; or one that, in normal use or after an ordinary failure (a crash, a restart, a network error), records wrong data, loses data or stops a user finishing a core flow. A path that needs a rare timing window, unusual hand edits or data that doesn't exist yet is a note." Each finding must name what it breaks, where, how to see it and what happens then; anything else is a note, and "no findings" is a valid result.

You hold the plan, the criteria and the human's words, not the code: take back findings and notes, never the diff, and fix nothing yourself. Send the builder, once, the findings that meet that rule. It fixes them in one pass and pushes, or says once why one is wrong, and you decide. No second reviewer: the review has passed when there's nothing to send, or the fixes are pushed and CI is green on the pushed head; a fix that can't get CI green in three tries stops for the human. Nothing merges, and no `slice` or `merge` stop comes, before then. List every finding not fixed and the notes, each with its reason, in the stop or the report.

In an ADE that manages worktrees and has its own skill for them (Orca's `orca-cli`), found by asking its CLI as that skill says, not the environment (a missing CLI or a failing check means outside), make each builder's worktree through that skill, as a child of the session's workspace, from the PR's target branch, without switching the human's view, and point the builder at its path. Elsewhere use the harness's isolation (`task` isolation in omp; `isolation: "worktree"` in Claude Code).

## Done means

- The real thing works end to end: run it, for a UI in a browser (omp's `browser` tool, or in Claude Code a headless one through the project's browser test tooling), never the human's own.
- The permanent end-to-end suite has one happy-path test per core flow in `docs/PRODUCT.md`, through the surface users use: the browser for a UI (an HTTP-only test doesn't count), the API or CLI otherwise. A slice that adds or changes a core flow updates that flow and its test, and flags it. With no harness yet and none named in the plan, the first slice that touches a core flow sets one up and records how to run it in `AGENTS.md`.
- External services sit behind an interface with a fake, and everything runs offline on the fakes.
- Somewhere to try it: the first slice with something to try, in a project with nowhere to try it, sets up the local run (fakes, seeded sample data, a test login) and records it in `AGENTS.md`'s "How to review" before it reports built; a hosted place is a `proposed` ADR.
- A PR is open (omp's `github` tool; `gh` in Claude Code), with CI green, after you merge the target branch in and run the checks again: slices built in parallel edit the same docs. It targets the feature's branch if one exists, otherwise `main`; your branch starts from that target, wherever your worktree started. Its description says `Closes #N` for a ticket's issue and `Part of #N` for a feature's: only the final PR closes the feature issue.
- The docs match reality, and stay short: update every doc the diff makes untrue (README, `AGENTS.md`, DESIGN, PRODUCT, ARCHITECTURE), and leave none naming a command, flag, config key, env var or path the diff removes or renames. A hard-to-reverse decision gets an ADR; a changed decision is a new ADR, and the old one's status line is all that changes. Tick the slice in the feature doc only if its feature has no issue and the doc isn't `shipped` (history: PRODUCT, ARCHITECTURE and ADRs win where it disagrees); `drive-feature` ticks the issue, and a builder never edits it.

## Review pack

Before a `merge` stop (a PR into `main`) or a `slice` stop (a feature's slice, or a batch limit `drive-feature` was given) pings the human, and once the review has passed, make this from the code as fixed, for the PR and the stop (under `drive-feature`, for your report):

- **Where to try it**, the first that exists: this PR's preview deploy (wait until it's live); a staging site the docs name; a local run on the fakes with seeded sample data and a test login you made. Say how to get the sample data the steps use.
- **Numbered test steps** written from the acceptance criteria, each with what the human should see; for a runtime without a UI, exact commands and their real output. No runtime: how the diff meets each criterion, with nothing to run, try or log in to.
- **A login**, in the chat stop only, when you made the account yourself (sample data locally, or a preview or staging site you can sign up on); otherwise say to use their own account and stay out of it. Never put a login in a PR, issue, commit or doc.

Use `AGENTS.md`'s "How to review"; when it's missing or wrong, work it out and fix it there.

## How to work

- Test first: write each acceptance test, one per criterion, at the outermost level that shows it (the browser for a UI flow, the API for a backend rule), and see it fail; then test-drive the inside until they pass. Delete the acceptance tests once green (git keeps them), keeping the unit tests and the core-flow end-to-end tests: acceptance tests pin this slice's details, while unit tests and the core-flow tests guard against regressions.
- What's written (`AGENTS.md`, the feature doc its feature issue links to, the docs) is binding; if something looks wrong, flag it rather than working around it.
- A slice is done when it's ticked on its feature issue (with no tracker, in the feature doc). If it depends on one that isn't done, stop and say which to build first.
- Make technical decisions yourself and keep a decision ledger: what you decided, and what it costs if wrong. It goes in the PR description.
- `risk` is the feature doc's when it sets one, else `AGENTS.md`'s. It sets how readily you ask about a business rule the docs and criteria don't settle (as `supercharge`'s "Working with the human" says; record any you don't ask about as an assumption in the ledger) and how many edge-case tests you write. Anything that commits outside the codebase (a new service or vendor, cost, data leaving the system) gets a `proposed` ADR (`adr` skill), and you stop for the human to accept it.
- If CI exceeds `ci_budget`, open an issue to speed it up, unless one is already open.
- Don't build compatibility for data, users or releases that don't exist yet.
- If the same failure survives three fixes, stop and say so.
- Report the slice built to whoever started you and wait: fix what you're sent, and merge nothing, until they say the review has passed. Then merge into a feature branch yourself; a PR into `main` waits for the human's approval if `approve` includes `merge`, then check CI is green and merge it yourself. Delete this slice's branch and any worktree added for it (in an ADE through it, never the session's own), once everything in them is merged: never anything else, anything holding unmerged work, the worktree your own session runs in or the branch checked out there. Keep a worktree that isn't merged, and say where it is in the report. At the stop, give the review pack, say exactly what to do, what to check, and what happens after ("reply `go` and I'll …").
- With `brain` installed, follow its "Before asking" and "Update step", also before removing or reworking code whose purpose isn't clear, and note what it settles in the decision ledger.
- Don't work around security controls (commit signing, auth, hooks). Stop and say so.
- If a feature named here isn't available, use an equivalent, or stop and say so. No equivalent replaces "not a fork" or "a different model": with no reviewer on another model, stop.

## Report

What shipped, the PR link, the decision ledger, anything flagged, and what the human should look at. Report what you checked, not what you suspect; if you couldn't check something, say so.
