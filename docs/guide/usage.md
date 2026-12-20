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
- **Slices:** one. A builder can build a whole small app in one go, and every extra slice costs a build, a review and a fix, so the plan cuts only work much bigger than that. When it cuts, each slice works end to end and has its own acceptance criteria, and the plan marks which can run in parallel.
- **ADRs** for the decisions that are hard to reverse. Each waits for you to sign off, and an accepted one is never edited, only superseded by a new one.

It stops with the plan, the ADRs and its questions, each with a default. It asks where a wrong guess would record wrong data or be hard to undo; the rest it decides, and writes down as assumptions in the spec. It tells you whether `go` will start a build. Reply `go`, or say what to change.

On `go` it pushes each spec and its ADRs to that feature's branch and opens one issue per feature. With `issues: none` there are no issues, and each slice checklist stays in its spec.

## Build

- **One feature:** the build starts in the planning session as soon as the plan is published, even if the feature has several slices.
- **Several features:** no build starts. You get one command per feature. Run each in its own fresh session when you're ready.

To start or resume manually, start the issue from your ADE or run `/drive-feature <issue URL>`. With `issues: none`, run `/drive-feature <spec path> <branch>` instead.

The session orchestrates the build: it writes no code and reads no diffs.

- **A builder per slice,** each a fresh subagent in its own worktree, in parallel where the plan marks. The builder uses TDD: it writes a test, sees it fail, then writes the code to make it pass. Which tests to write is the builder's call. Before it reports, it checks each acceptance criterion the way a user would, for example in a browser. The setup and security the project needs are the builder's job, whether or not the spec names them.
- **One review per slice,** by a reviewer with a fresh context, on a different model where your harness has one. A finding names the acceptance criterion it breaks, a security hole, or the way a user loses data or gets stuck; a case that needs rare timing or input nobody would type is only a note. The builder fixes the findings once, or says why one is wrong, and then the orchestrator decides. There is no second review.
- **The slice is merged** into the feature branch, with no PR of its own, and ticked on the issue, or in the spec. If the session ends, a fresh one resumes from the unticked slices.

A builder's question comes to you through the session, and the other slices keep going. Otherwise the build doesn't stop until the PR; to stop more often, say so in the request, for example "stop after each slice". To change the plan mid-build, tell the session: it updates the spec and tells the builders it affects.

## Test

When every slice is merged, the session updates the docs the feature made untrue and opens one PR. You get:

- **Numbered testing steps** from the acceptance criteria, each with what you should see, including what only you can check, such as a real device or real files.
- **A place to try it,** where there is something to run: the PR's preview where your CI deploys one, otherwise a dev server it starts, with sample data.
- **A login,** if it needs one, in the chat only, never in the repo or the PR.

The PR says what shipped, the assumptions made, and any review finding that wasn't fixed, with the reason. If its CI took longer than [`ci_budget`](config.md#ci_budget), the session opens an issue to speed it up. Reply `go`: it merges the PR and removes the branches and worktrees it created. You never merge anything yourself.

## The issue

One issue per feature, written for you first: the command that builds it, why, what changes, the slices as a checklist, and a link to the spec, which holds the acceptance criteria. The checklist shows how far the feature is.
