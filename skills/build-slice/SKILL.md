---
name: build-slice
description: Build one vertical slice to done. Tests first, a real end-to-end check, an independent review by a different model, a PR with green CI, and updated docs. Use for a ready-for-agent issue, a slice from a feature doc, or a change handed to it by supercharge or drive-feature.
---

# build-slice

Ship one slice so it's verifiably done and the docs still tell the truth.

Build only this slice. Anything else you notice goes in the report. A one-issue feature's slice (its feature issue has no sub-issues) is built only when `drive-feature` runs you; otherwise say so, and stop.

`docs/` here means the folder set by `docs` in `AGENTS.md` (default `docs`).

## Starting a builder

If you're the session, not a subagent, hand this slice to a fresh builder subagent, not a fork (in omp a `task` subagent; in Claude Code, model `sonnet`), with the issue URL, and run this skill there. Relay its questions and `proposed` ADRs to the human and the answers back, relay its stop, and on `go` merge and clean up as below.

Whoever starts a builder, the session or `drive-feature`, is its orchestrator, and reviews its slice. The builder reports the slice built, its PR open and CI green (with no GitHub remote, its branch committed and the checks in `AGENTS.md` passing), and starts no reviewer; you start one, fresh, not a fork, on a different model from the builder, given the acceptance criteria, the PR (or the branch and checkout path) and the paths of the docs in the docs rule below, and told to flag any doc the diff made untrue and to fix nothing. In omp that's the `reviewer` agent (you pick the agent, not the model); in Claude Code `opus` for a `sonnet` builder, otherwise `sonnet`. With no such reviewer, stop and say so; never review on the builder's model. Tell it each finding must name what it breaks (an acceptance criterion, a written rule, a doc the diff made untrue, or behaviour on a state the code can reach), where, how to see it and what happens then; anything else it noticed is a note, and "no findings" is a valid result.

You hold the plan, the criteria, the human's words and `risk`, not the code, so you decide which findings the builder fixes: take back findings, never the diff, and fix nothing yourself. Send it only what's worth fixing at the project's `risk`: at `low`, what breaks a criterion or a written rule; at `medium`, also a reachable defect that records wrong data, is hard to undo or stops a user finishing a core flow; at `high`, any defect on a reachable state. A doc the diff made untrue is fixed at every level. The builder fixes what it's sent, or says why a finding is wrong; weigh its objection against the reviewer's evidence, and decide. Then start a reviewer with only the findings you sent and the builder's fix commits: does each fix hold, and did it break what it touched. Nothing is reviewed from scratch again. A finding that survives three fixes stops for the human. The review has passed when no finding is left to send; until then nothing merges and no `slice` or `merge` stop is reached. Then tell the builder to go on. List every finding that wasn't fixed, and the notes, each with the reason, in the stop or the report.

Before starting any builder, you or `drive-feature` check from your own checkout whether you're in an ADE that manages worktrees and has its own skill for them (Orca's `orca-cli` is one): ask the ADE's CLI, as that skill says, not the environment. A folder workspace with no Git checkout, a missing CLI or a failing check all mean outside, where nothing changes. In an ADE, make each builder's worktree through that skill, as a child of the session's workspace, so the ADE nests it under the session's; start its branch from the PR's target branch (the feature's branch, or `main` for a ticket); don't switch the human's view to it. Point the builder at the path the ADE returns, instead of `task` isolation or Claude Code's `isolation: "worktree"`, and remove the worktree through the ADE, never the session's own, once it's merged. The rest is for the builder; a subagent builds itself.

## Done means

- Acceptance tests came first: one per acceptance criterion, at the outermost level that shows it (the browser for a UI flow, the API for a backend rule), seen failing. The inside was then test-driven until they passed.
- The real thing works end to end: run it, and for a UI use a browser: omp's `browser` tool, or in Claude Code a headless browser through the project's browser test tooling, never the human's own.
- Unit tests written while test-driving stay; only the slice's acceptance tests are deleted once they pass (git keeps them).
- The permanent end-to-end suite has one happy-path test per core flow in `docs/PRODUCT.md`, through the surface users use: the browser for a UI (an HTTP-only test doesn't count), the API or CLI otherwise. If this slice adds or changes a core flow, update that flow and its test, and flag it. With no end-to-end harness yet and none named in the plan (a ticket, an older plan), the first slice that touches a core flow sets one up and records how to run it in `AGENTS.md`.
- Every external service sits behind an interface with a fake, and the whole thing runs offline on the fakes.
- Reviewed by someone else, never by you: report the slice built, with its PR open and CI green (next item), to whoever started you, and wait. Fix the findings you're sent and report the commits of the fixes, or say why one is wrong; they decide. Merge nothing before they say the review has passed.
- A PR is open (omp's `github` tool; `gh` in Claude Code), with CI green. Before opening it, merge the target branch in and run the checks again: slices built in parallel edit the same docs. It targets the feature's branch (`feature/NNNN-*`) if one exists, otherwise `main`; your branch starts from that target, wherever your worktree started. Given an issue, the PR description says `Closes #N` for it; GitHub acts on that only for PRs into the default branch, so when you merge into a feature branch, close the issue with `gh issue close`. A one-issue feature's slice says `Part of #N` instead: only the final PR closes the feature issue. With no GitHub remote, use local branches and run the checks in `AGENTS.md` in place of CI.
- When your work will reach a `merge` stop (a PR into `main`) or a `slice` stop (a feature's slice, or a batch limit `drive-feature` was given), the review pack below is made once the review has passed, from the code as fixed, and ready before the human is pinged. Under `drive-feature` that is the slice PR's screenshots and the pack's other parts in your report.
- The docs match reality, and stay short: every doc the diff makes untrue is updated: README, `AGENTS.md` and DESIGN as well as `docs/PRODUCT.md` (what users see, not the numbers behind it) and `docs/ARCHITECTURE.md`. For each command, flag, config key, env var or path the diff removes or renames, no doc still mentions the old name. ADRs written for decisions that are hard to reverse, superseding any they contradict, and the slice ticked off in the feature doc, unless it's `shipped` (history: PRODUCT, ARCHITECTURE and ADRs win where it disagrees) or its feature is one issue: `drive-feature` ticks the issue, and a builder never edits it.

## Review pack

The human shouldn't have to ask for evidence, find where it runs or work out a login. Have this ready, in the PR and in the stop:

- **Evidence**, by what the diff changes. A UI: one screenshot per acceptance criterion, taken in the browser you used above, each named for its criterion. A runtime without a UI: the exact commands and their real output. No runtime: how the diff meets each criterion, with nothing to run, try or log in to.
- **Screenshots go into the PR description with `gh pr create` or `gh pr edit --attach '<file>#<alt>'` (gh 2.99+), each shown inline under its criterion; check every one uploaded.** In omp run `gh` through bash: the `github` tool lacks `--attach`. Never commit an image. With no GitHub remote or an older `gh`, save them as files outside the repo (such as `~/supercharge-review/<slice>/`), so they outlive the worktree, and list their paths in the stop; with an old `gh`, also say to update it.
- **Where to try it**, the first that exists: this PR's preview deploy (wait until it's live); a staging site the docs name; the exact local commands, offline on the fakes with sample data. Set nothing new up.
- **Numbered test steps** written from the acceptance criteria, each with what the human should see.
- **A login**, in the chat stop only, when you made the account yourself: sample data locally, or a preview or staging site you can sign up on. Otherwise say to use their own account and stay out of it. Never put a login in a PR, issue, commit or doc.

Use `AGENTS.md`'s "How to review" (preview URL pattern or local run command, how a test login is made, no credentials); when it's missing or wrong, work it out and fix it there.

## How to work

- Read `AGENTS.md` and the relevant docs first; given a slice issue, also the feature doc its feature issue links to. What's written is binding; if something looks wrong, flag it rather than working around it.
- A slice is done when it's ticked on its feature issue; in a feature planned with sub-issues, when its issue is closed; with no tracker, when it's ticked off in the feature doc. If the slice depends on one that isn't done, stop and say which to build first.
- Make technical decisions yourself and keep a decision ledger: what you decided, and what it costs if wrong. It goes in the PR description.
- Ask about a business rule the docs and acceptance criteria don't settle as `supercharge`'s "Working with the human" says: only as far as `risk` says (`low`, when you can't go on; `medium`, where a wrong guess records wrong data or is hard to undo; `high`, any rule that isn't written down), in one batch, each question with your default. Record any rule you don't ask about as an assumption in the ledger. Anything that commits outside the codebase (a new service or vendor, cost, data leaving the system) gets a `proposed` ADR (`adr` skill), and you stop for the human to accept it.
- Let risk set the rigour: higher risk gets more edge-case tests (unit tests, which stay).
- If CI exceeds `ci_budget`, open an issue to speed it up, unless one is already open.
- Don't build compatibility for data, users or releases that don't exist yet.
- If the same failure survives three fixes, stop and say so.
- Once the review has passed and the orchestrator says so, merge into a feature branch yourself. A PR into `main` waits for the human's approval if `approve` includes `merge`; once they approve, check CI is green and merge it yourself. Then delete this slice's branch and any worktree added for it (in an ADE, as above, not `git worktree remove`), once everything in them is merged: never anything else, never anything holding unmerged work, and never the worktree your own session runs in or the branch checked out there. Keep a worktree that isn't merged, and say where it is in the report. At the stop, give the review pack, say exactly what to do, what to check, and what happens after ("reply `go` and I'll …").
- Unless `drive-feature` runs you, if every other slice of its feature is done, end your stop and report with: start feature issue #N from your ADE (or run `/drive-feature <its URL>`) to finish. `drive-feature` skips the done slices and only does the finish.
- With the `brain` skill installed and its binary already cached (never start its download), search it yourself before you ask, decide or record an assumption about anything your task and the top-level docs (`AGENTS.md`, PRODUCT, ARCHITECTURE) don't settle, and before removing or reworking code whose purpose isn't clear, even when the task orders it, and note what it settles in the decision ledger instead of deciding again; when you merge into `main` yourself, run its update step right after and relay its report.
- Don't work around security controls (commit signing, auth, hooks). Stop and say so.
- If a feature named here isn't available, use an equivalent, or stop and say so. No equivalent replaces "not a fork" or "a different model".

## Report

What shipped, the PR link, the decision ledger, anything flagged, and what the human should look at. Report what you checked, not what you suspect; if you couldn't check something, say so.
