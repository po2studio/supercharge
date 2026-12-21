# Usage

## Setup (once)

Install the skills and [set the models](models.md). That's all: the first `/supercharge` in a project sets it up.

Claude Code needs v2.1.283 or later, where auto mode is the starting permission mode. On an older version, or where auto mode isn't the starting mode, start with `claude --permission-mode auto`. Claude Code is supported but untested.

## Plan

Run `/supercharge <request>`, from one line to a full write-up, for example `/supercharge export a month's receipts as a CSV`.

The first time in a project, it reads the code and writes `AGENTS.md` (with the [settings](config.md)) and the docs: `PRODUCT.md`, `ARCHITECTURE.md`, and `BUSINESS.md` and `DESIGN.md` only when there is something to say. It stops for you to check them. What you write in them is binding. After changes made outside Supercharge, ask it to refresh the docs and it does the same again.

A tiny change (small, obvious and low-risk) skips the plan: the agent makes it on the spot, tests first, with no spec, issue or subagents, and opens a PR for your `go`.

Otherwise it plans:

- **A spec per feature** in `docs/features/`: why, what changes, acceptance criteria you can observe, and what's out of scope.
- **ADRs** for the decisions that are hard to reverse. Each waits for you to sign off, and an accepted one is never edited, only superseded by a new one.

The planner checks what the project already knows and challenges questionable assumptions. Your decisions stand. It keeps the spec proportional to the request and asks only where a wrong guess could cause real harm, record wrong data or be hard to undo. It records other assumptions in the spec.

It stops with the plan, the ADRs and its questions, each with a default. It tells you whether `go` will start a build. Reply `go`, or say what to change.

On `go` it pushes each spec and its ADRs to that feature's branch and opens one issue per feature unless `issues: none`. You approve the outcome. The division of work comes later.

## Build

- **One feature:** the build starts in the planning session as soon as the plan is published.
- **Several features:** no build starts. You get one command per feature. Run each in its own fresh session when you're ready.

To start or resume manually, start the issue from your ADE or run `/swarm-feature <issue URL>`. With `issues: none`, run `/swarm-feature <spec path> <branch>` instead. Use these commands even for older plans. If you installed the skills individually, install `swarm-feature` alongside the updated planner and builder.

The session orchestrates the build. It can read code and diffs and build all, some or none of the feature itself.

- **Divide the work.** The orchestrator prefers builders for substantial work and builds directly when a handoff would cost more than it saves. Independent work can run in parallel.
- **Build and integrate.** For a behaviour change or bug fix, whoever builds writes a test, sees it fail for the right reason, makes it pass and simplifies as needed with tests green. Everyone handles setup, security and relevant checks. The orchestrator commits direct work to the feature branch. Each fresh builder gets its own worktree, context and definition of done, then merges into that branch and reports. A tick means the work is on the branch, not that the feature passed verification.
- **Verify the whole feature.** Even if the session built everything, two fresh agents work in parallel on the same integrated revision against the approved spec. Neither edits code. A reviewer checks the whole diff for correctness, security and maintainability, using a different model from the implementer where available. A tester tries the intended flow as a user would, in a browser for web UI, and reports evidence or a gap and reason for each criterion.
- **Check repairs.** No findings? No extra round. Otherwise the orchestrator settles disputes on evidence. After a fix, the reviewer checks the change and its impact, and the tester repeats failed and affected checks. If fixing CSV quoting breaks a previously passing export of accented names, that regression gets fixed and checked too. The same agents return where possible. A rewrite can warrant full verification again; unchanged work doesn't routinely get another review.

A builder's question comes to you through the session, and the other slices keep going. Otherwise the build doesn't stop until the PR; to stop more often, say so in the request, for example "stop after each slice". To change the plan mid-build, tell the session: it updates the spec and tells the builders it affects.

## Test

After verification, the session updates the docs the feature made untrue and opens one PR. You get:

- **Numbered testing steps** from the acceptance criteria, each with what you should see, including what only you can check, such as a real device or real files.
- **A place to try it,** where there is something to run: the PR's preview where your CI deploys one, otherwise a dev server it starts, with sample data.
- **A login,** if it needs one, in the chat only, never in the repo or the PR.

The PR says what shipped, what was assumed and what was verified. It explains any blockers, unresolved findings and unverified behaviour. If its CI took longer than [`ci_budget`](config.md#ci_budget), the session opens an issue to speed it up unless one exists. Reply `go`: it merges the PR and removes the branches and worktrees it created. You never merge anything yourself.

## The issue

The issue starts with the command, why, what changes and a link to the spec. The spec holds the acceptance criteria. During the build only the orchestrator updates the checklist of work, verification and outstanding fixes. With `issues: none`, that checklist lives in the spec on the feature branch. A fresh session uses the checklist and branch to pick up unfinished work without the original chat.
