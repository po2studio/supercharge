---
name: build-slice
description: Builds and fixes changes, tests first. Use for direct and delegated work, including verification repairs.
---

# build-slice

Build only what's in scope. Keep the code simple and maintainable. Follow the spec when there is one, and include the setup and security the change needs.

## Build

1. For behaviour changes, write a test, see it fail for the right reason, make it pass, then simplify if needed with tests green.
2. Keep "How to review" in `AGENTS.md` true: where there's something to run, one command starts it with sample data and a test login if needed.
3. Check the change against its criteria and run the relevant project checks.

## Integrate and report

For planned features, work counts once it's on the feature branch. The orchestrator owns progress and other docs.

- **Direct:** commit to the feature branch. No self-handoff, self-merge or self-report.
- **Delegated:** use your own worktree. Merge into the feature branch when checks pass, without a PR or slice review. Tell the orchestrator what changed for users or architecture, assumptions, and checks run or missed. Include the report in the merge commit.

For verification repairs, follow the same steps. Delegates give evidence on disputed findings; the orchestrator decides.

## Rules

- If a wrong guess risks material harm, wrong data or a hard-to-undo change, ask. Direct implementers ask the human with a default; delegates ask the orchestrator. Otherwise record the assumption.
- With the `brain` skill installed, search it before you ask or assume.
- Tests never call a real external service.
- Report what you checked, not what you suspect.
