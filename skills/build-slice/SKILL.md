---
name: build-slice
description: Build one vertical slice to done. Tests first, a real end-to-end check, an independent review by a different model, a PR with green CI, and updated docs. Use for a ready-for-agent issue, a slice from a feature doc, or a change handed to it by supercharge or drive-feature.
---

# build-slice

Ship one slice so it's verifiably done and the docs still tell the truth.

Build only this slice. Anything else you notice goes in the report. A one-issue feature's slice (its feature issue has no sub-issues) is built only when `drive-feature` runs you; otherwise say so, and stop.

If you're the session, not a subagent, hand this slice to a fresh builder subagent, not a fork (in omp a `task` subagent; in Claude Code, model `sonnet`), with the issue URL, and run this skill there. Relay its questions and `proposed` ADRs to the human and the answers back, relay its stop, and on `go` merge and clean up as below.

Before starting any builder, you or `drive-feature` resolve `<orca>` once and probe from your own checkout: `<orca>` is `$ORCA_CLI_COMMAND` if set, else `orca-ide` on Linux, else `orca`, but never a bare `orca` on Linux (it's a screen reader), even if the variable names it; use `orca-ide` there. You're in Orca when `<orca> worktree show --worktree active --json` succeeds and its `result.worktree.head` is non-empty (a folder workspace has no Git checkout, so no commit), whatever the environment says; a folder workspace, no executable or a failing check all mean outside, where nothing changes. In Orca, create the builder's worktree through Orca with that same `<orca>`, so the slice shows under the session's worktree in Orca's sidebar: `<orca> worktree create --name <slice> --parent-worktree active --base-branch <the feature branch, or main for a ticket> --branch <slice branch> --setup skip --json`, without `--activate`. Point the builder at the path it returns, instead of `task` isolation or Claude Code's `isolation: "worktree"`, and remove the worktree through Orca once it's merged (`<orca> worktree rm --worktree <id> --json`). The rest is for the builder; a subagent builds itself.

`docs/` here means the folder set by `docs` in `AGENTS.md` (default `docs`).

## Done means

- Acceptance tests came first: one per acceptance criterion, at the outermost level that shows it (the browser for a UI flow, the API for a backend rule), seen failing. The inside was then test-driven until they passed.
- The real thing works end to end: run it, and for a UI use a browser: omp's `browser` tool, or in Claude Code a headless browser through the project's browser test tooling, never the human's own.
- Unit tests written while test-driving stay; only the slice's acceptance tests are deleted once they pass (git keeps them).
- The permanent end-to-end suite has one happy-path test per core flow in `docs/PRODUCT.md`, through the surface users use: the browser for a UI (an HTTP-only test doesn't count), the API or CLI otherwise. If this slice adds or changes a core flow, update that flow and its test, and flag it. With no end-to-end harness yet and none named in the plan (a ticket, an older plan), the first slice that touches a core flow sets one up and records how to run it in `AGENTS.md`.
- Every external service sits behind an interface with a fake, and the whole thing runs offline on the fakes.
- An independent review passed: a fresh subagent, not a fork, on a different model from the builder, given the acceptance criteria, the diff and the paths of the docs in the docs rule below, and told to flag any doc the diff made untrue. In omp that's the `reviewer` agent (you pick the agent, not the model); in Claude Code `opus` for a `sonnet` builder, otherwise `sonnet`. With no such reviewer, stop and say so; never review on the builder's model. Fix the findings, or record why not.
- A PR is open (omp's `github` tool; `gh` in Claude Code), with CI green. Before opening it, merge the target branch in and run the checks again: slices built in parallel edit the same docs. It targets the feature's branch (`feature/NNNN-*`) if one exists, otherwise `main`; your branch starts from that target, wherever your worktree started. Given an issue, the PR description says `Closes #N` for it; GitHub acts on that only for PRs into the default branch, so when you merge into a feature branch, close the issue with `gh issue close`. A one-issue feature's slice says `Part of #N` instead: only the final PR closes the feature issue. With no GitHub remote, use local branches and run the checks in `AGENTS.md` in place of CI.
- When your work will reach a `merge` stop (a PR into `main`) or a `slice` stop (a feature's slice, or a batch limit `drive-feature` was given), the review pack below is ready before the human is pinged. Under `drive-feature` that is the slice PR's screenshots and the pack's other parts in your report.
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
- Ask about a business rule the docs and acceptance criteria don't settle only as far as `risk` says: `low`, when you can't go on without an answer; `medium`, where a wrong guess records wrong data or is hard to undo; `high`, any rule that isn't written down. Ask in one batch, each question with your default, and record any rule you don't ask about as an assumption in the ledger. Before anything that commits outside the codebase (a new service or vendor, cost, data leaving the system), write a `proposed` ADR and stop for the human to accept it; on `go`, set it `accepted`.
- Let risk set the rigour: higher risk gets more edge-case tests (unit tests, which stay) and a stricter review.
- If CI exceeds `ci_budget`, open an issue to speed it up, unless one is already open.
- Don't build compatibility for data, users or releases that don't exist yet.
- If the same failure or review finding survives three fixes, stop and say so.
- Merge into a feature branch yourself. A PR into `main` waits for the human's approval if `approve` includes `merge`; once they approve, check CI is green and merge it yourself. Then delete this slice's branch and any worktree added for it (in Orca through `worktree rm`, not `git worktree remove`), once everything in them is merged: never anything else, never anything holding unmerged work, and never the worktree your own session runs in or the branch checked out there. Keep a worktree that isn't merged, and say where it is in the report. At the stop, give the review pack, say exactly what to do, what to check, and what happens after ("reply `go` and I'll …").
- Unless `drive-feature` runs you, if every other slice of its feature is done, end your stop and report with: start feature issue #N in Orca (or run `/drive-feature <its URL>`) to finish. `drive-feature` skips the done slices and only does the finish.
- With the `brain` skill installed and its binary already cached, before removing or reworking code whose purpose isn't clear, search it for why and cite what you find in the decision ledger; when you merge into `main` yourself, run its update step right after and relay its report.
- Don't work around security controls (commit signing, auth, hooks). Stop and say so.
- If a feature named here isn't available, use an equivalent, or stop and say so. No equivalent replaces "not a fork" or "a different model".

## Report

What shipped, the PR link, the decision ledger, anything flagged, and what the human should look at. Report what you checked, not what you suspect; if you couldn't check something, say so.
