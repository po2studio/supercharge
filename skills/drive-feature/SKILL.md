---
name: drive-feature
description: Build a planned feature end to end. Runs build-slice for each slice, then reports back once. Use when a feature doc or issue with slices exists and the human wants it built.
---

# drive-feature

Don't build slices yourself.

`docs/` here means the folder set by `docs` in `AGENTS.md` (default `docs`).

## How to work

- Work on the feature's branch `feature/NNNN-short-slug`: the existing one, otherwise a new one from `main`. Before builders start, make sure it exists locally and, with a GitHub remote, there.
- Read the feature doc and its feature issue, if any. Skip the slices that are done, as `build-slice` defines it; if none are left, go straight to the finish.
- Build each slice with `build-slice`, in dependency order, starting its builder and reviewing it as "Starting a builder" says, its worktree based on the feature branch. Keep your own context small: take back reports and findings, never diffs. If a builder dies, resume it or start a new one from where it stopped; don't finish its slice yourself.
- Once a slice's review has passed, tell its builder to merge it into the feature branch; once it's merged, tick it on the feature issue's checklist if it has one (reading the body again just before you edit it), release its builder so its worktree is removed (in an ADE, as `build-slice` says), and check your own checkout is still clean. Keep a worktree that isn't merged or holds uncommitted changes, and say where it is in the report.
- Build in parallel the slices the feature doc marks as buildable together; if it doesn't mark them, only slices that share no screen, table, module or rule.
- For "only slice N", build N and stop: no other slices, no finish. If the human gives a limit ("build 3 slices", "at most 2 at once", "one at a time"), keep to it: after that many slices stop as for `slice` below, and on `go` carry on with the next batch.
- If `approve` includes `slice`, stop after each slice, or each batch built together, is merged into the feature branch, with `build-slice`'s review pack for each slice, except that where to try it is its order applied to the merged feature branch (the slice PR's preview if still live) and a login is given only if the account works there. Add the findings not fixed and the checks only a human can do. On `go`, start the next; if they report a problem, fix it first.
- Stop for the human only at a step listed in `approve` (read it from `AGENTS.md` when you get there; the human may have changed it), or when a question blocks the work, including a `proposed` ADR from a builder: pass it to the human, and the answer back. When you stop, say exactly what to do, what to check, and what happens after ("reply `go` and I'll …"). Otherwise keep going: park the blocked slice and carry on with the others.

## When the plan changes

If the human changes the plan during a build:

1. A changed decision is a new ADR; the old one changes only its status line.
2. Edit the feature doc on the feature branch; it reaches `main` at the finish.
3. Tell active builders what changed, and to merge the feature branch before they report.
4. The builder that holds a slice the change invalidates reworks it.

## Finish

Tick each step as you do it. `living-docs` is its own step.

1. Check that every core flow the feature doc lists has a passing happy-path end-to-end test, as `build-slice` defines it. Build a missing one with `build-slice`. Flag gaps from before this feature in the report.
2. Check that the docs describe what actually shipped: PRODUCT, ARCHITECTURE, the feature doc. Fix any drift you find in them, including drift from before this feature. Where an ADR is contradicted or made untrue, write a new one superseding it; the old one's status line is all that changes. Where docs conflict on a product rule, say which rule the code follows today, and flag it.
3. Run `living-docs` yourself, not in a subagent, on the feature branch, even if the docs look current. Set the status to `shipped`; after that nothing updates the doc.
4. Open one PR from the feature branch into `main`, with `Closes #N` for the feature issue if there is one and the checks only a human can do (real devices, real files) as a checklist. If `approve` includes `merge`, first make `build-slice`'s review pack for it on the merged feature branch, using the final PR's preview (not a slice PR's), else a staging site, else the local run, with steps and sample data fresh from the feature's criteria; then stop for the human's approval. Check CI is green and merge it yourself, and clean up the branches and worktrees this run created, never the worktree your own session runs in or the branch checked out there.
5. With `brain` installed, follow its "Update step" after the final PR merges into `main`, giving it the feature doc and the merged PRs, and add its report to yours.
6. Hand back one report: the finish checklist, ticked, with why any step didn't run; what shipped, with links; the combined decision ledger; anything flagged or parked, and the findings not fixed with their reasons; what needs human review; last, the stop. Once nothing is left, say to start a new session for the next request; the docs carry everything.
