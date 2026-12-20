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

It stops with the plan, the ADRs and its questions, each with a default. It asks where a wrong guess would record wrong data or be hard to undo; the rest it decides, and writes down as assumptions in the spec. It tells you whether `go` will start a build. Reply `go`, or say what to change.

On `go` it pushes each spec and its ADRs to that feature's branch and opens one issue per feature unless `issues: none`. You approve the outcome. The division of work comes later.

## Build

- **One feature:** the build starts in the planning session as soon as the plan is published.
- **Several features:** no build starts. You get one command per feature. Run each in its own fresh session when you're ready.

To start or resume manually, start the issue from your ADE or run `/swarm-feature <issue URL>`. With `issues: none`, run `/swarm-feature <spec path> <branch>` instead. Use these commands even for older plans. If you installed the skills individually, install `swarm-feature` alongside the updated planner and builder.

The session orchestrates the build: it writes no code and reads no diffs.

- **Divide the work.** The orchestrator chooses the fastest way to deliver maintainable code. It can use one builder, run several in parallel or change the split as it learns. A slice might be just the CSV writer or the whole export flow.
- **Build and merge.** Each fresh builder gets its own worktree, context and a clear definition of done. It writes a failing test, makes it pass, then refactors. Builders handle setup and security, run the relevant checks, merge into the feature branch and report. A tick means merged, not yet verified as a feature.
- **Verify the whole feature.** Two fresh agents work in parallel on the same revision. A reviewer checks the complete change for correctness, security and maintainability, using a different model from the builders where available. A tester tries every criterion as a user would, in a browser for a web UI, and reports evidence or what couldn't be checked.
- **Fix once.** The responsible builders address findings in parallel where possible. The orchestrator settles disputes and has failed checks rerun on the combined result. There's no second review.

A builder's question comes to you through the session, and the other slices keep going. Otherwise the build doesn't stop until the PR; to stop more often, say so in the request, for example "stop after each slice". To change the plan mid-build, tell the session: it updates the spec and tells the builders it affects.

## Test

After verification, the session updates the docs the feature made untrue and opens one PR. You get:

- **Numbered testing steps** from the acceptance criteria, each with what you should see, including what only you can check, such as a real device or real files.
- **A place to try it,** where there is something to run: the PR's preview where your CI deploys one, otherwise a dev server it starts, with sample data.
- **A login,** if it needs one, in the chat only, never in the repo or the PR.

The PR says what shipped, the assumptions made, and any review finding that wasn't fixed, with the reason. If its CI took longer than [`ci_budget`](config.md#ci_budget), the session opens an issue to speed it up. Reply `go`: it merges the PR and removes the branches and worktrees it created. You never merge anything yourself.

## The issue

The issue starts with the command, why, what changes and a link to the spec. The spec holds the acceptance criteria. During the build only the orchestrator updates the checklist of work, verification and outstanding fixes. With `issues: none`, that checklist lives in the spec on the feature branch. A fresh session uses the checklist and branch to pick up unfinished work without the original chat.
