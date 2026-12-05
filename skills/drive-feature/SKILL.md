---
name: drive-feature
description: Build a planned feature end to end. Runs build-slice for each slice, then reports back once. Use when a feature doc or issue with slices exists and the human wants it built.
---

# drive-feature

Get a whole feature built while the human is away, then hand back one clear report.

Don't build slices yourself.

`docs/` here means the folder set by `docs` in `AGENTS.md` (default `docs`).

## How to work

- Read `AGENTS.md`. Work on the feature's branch `feature/NNNN-short-slug`: the existing one if an earlier session started it, otherwise a new one from `main`.
- On it, read the feature doc and its feature issue, if any (given the issue, the doc it links to). Skip the slices that are done, as `build-slice` defines it; if none are left, go straight to the finish.
- Build each slice with `build-slice` in its own fresh subagent, not a fork (in omp a `task` subagent; in Claude Code, model `sonnet`), in dependency order, starting a slice only once its dependencies are done. In an ADE, create each builder's worktree as `build-slice` says, based on the feature branch. Before starting builders, make sure the feature branch exists locally and, with a GitHub remote, there too, so builders can branch from it and target their PRs at it. Keep your own context small: take back only each slice's report, never its diffs. If a subagent dies, resume it or start a new one from where it stopped.
- Once a slice is merged into the feature branch, tick it on the feature issue's checklist (if it has one), reading the body again just before you edit it; then release its builder so its worktree is removed (in an ADE, as `build-slice` says), and check your own checkout is still clean. Keep the worktree of a slice that isn't merged, or that holds uncommitted changes, and say where it is in the report.
- By default, build in parallel the slices the feature doc marks as buildable together, each in an isolated worktree (in an ADE as `build-slice` defines it, the one above; outside it, in Claude Code, `isolation: "worktree"`). If the doc doesn't mark them, build in parallel only slices that share no screen, table, module or rule.
- If the human asks for only slice N, build just that slice, then stop; don't start other slices or the finish. If they give a limit ("build 3 slices", "at most 2 at once", "one at a time"), keep to it. After that many slices, stop as for `slice` below, and on `go` carry on with the next batch.
- If `approve` includes `slice`, stop after each slice, or each batch built together, is merged into the feature branch so the human can try it, with the review pack `build-slice` defines for each slice: its screenshots in the slice PR, where to try it (the slice PR's preview if still live, else as `build-slice` says, run from a checkout of the feature branch, as the slice's worktree is gone), numbered steps from its acceptance criteria, the login only if the account works where you point them (else they use their own), and the checks only a human can do. On `go`, start the next; if they report a problem, fix it first.
- Stop for the human only at a step listed in `approve` (read it from `AGENTS.md` when you get there; the human may have changed it), or when a question blocks the work, including a `proposed` ADR from a builder: pass it to the human, and the answer back. When you stop, say exactly what to do, what to check, and what happens after ("reply `go` and I'll …"). Otherwise keep going: park the blocked slice and carry on with the others.

## Finish

When the finish starts, copy these steps as a checklist and tick each as you do it. `living-docs` is its own step.

1. Check that every core flow the feature doc lists has a passing happy-path end-to-end test, as `build-slice` defines it. Get a missing one built with `build-slice`; don't skip it. Flag gaps from before this feature in the report.
2. Check that the docs describe what actually shipped: PRODUCT, ARCHITECTURE, ADRs, the feature doc. Fix any drift you find in them, including drift from before this feature. Check new ADRs against older ones; supersede any they contradict. Where docs conflict on a product rule, say which rule the code follows today, and flag it.
3. Run the `living-docs` skill yourself, not in a subagent, on the feature branch, even if the docs look current. Set the status to `shipped`; after that nothing updates the doc.
4. Open one PR from the feature branch into `main`, with the report as its description, `Closes #N` for the feature issue if there is one, and the checks only a human can do (real devices, real files) as a checklist. If `approve` includes `merge`, first make `build-slice`'s review pack yourself on the feature branch now that every slice is merged: evidence for the feature's acceptance criteria taken fresh (not copied from the slice PRs), screenshots attached to this PR (without a GitHub remote or with an old `gh`, as local files, as `build-slice` says), and the steps, where to try it (waiting for this PR's preview) and any login in the stop; then stop for the human's approval. Once they approve, check CI is green, merge it yourself, and clean up the branches and worktrees this run created, never the worktree your own session runs in or the branch checked out there. Otherwise merge it once CI passes.
5. With the `brain` skill installed and its binary already cached, run its update step after the final PR merges into `main`, giving it the feature doc and the merged PRs so it edits, in place, the documents in its `update: true` sources that the feature made untrue, and add its report to yours.
6. Hand back one report:
   - the finish checklist, ticked, with why any step didn't run
   - what shipped, with links
   - the combined decision ledger
   - anything flagged or parked
   - what needs human review, most important first
   - last, the stop: what the human does now, and what happens after. Once nothing is left, say to start a new session for the next request; the docs carry everything.
