# 0007: Builders and reviewers run on their role's model in an ADE

Issue: none; the owner asked for it in the session, 2026-12-11.

## Why
In a run on 2026-12-11 the orchestrator started a slice's builder as an Orca worker, and it ran on Claude Fable 5.2 ($8 / $40) instead of Claude Sonnet 5.5 ($2 / $10). Three things caused it:

- An Orca worker is a top-level omp session, so it runs on `default`. omp's `task` and `slow` roles reach only the subagents omp starts itself.
- Orca has no model setting. The model is chosen at each launch, and Orca's guide tells an agent to pass one only when the user named it.
- The [models guide](../guide/models.md) said builders run on `task`, with no exception.

Building uses most of the tokens, so this is where a wrong model costs most.

The owner's `task` role also held `anthropic/claude-sonnet-5.5`. omp lists that model as `anthropic/claude-sonnet-5-5`, and the dotted spelling is OpenRouter's. The guide's check, `omp config get modelRoles`, only shows what was typed, so it didn't catch it.

## What changes
- `drive-feature` tells the orchestrator that a builder or reviewer started as its own session, not a subagent, starts on the default model, and to pass the one the harness sets for its role.
- The models guide says what happens in an ADE, with Orca's flags, says which providers spell versions with dashes and which with dots, and gives a check that catches a mistyped ID.
- The `drive-feature` word budget goes from 536 to 562 for the line. The three workflow skills' budgets add up to 1,549, under the cap of 1,550 ([feature 0006](0006-the-core.md)).

## Acceptance criteria
1. `drive-feature` says, in role words and naming no harness, ADE or model, that a builder or reviewer started as its own session is started on its role's model.
2. The models guide says a session an ADE starts runs on `default`, names `--model @task` and `--model @slow` for Orca, and says where to see a worker's model.
3. The models guide says `anthropic/` IDs use dashes and `openai-codex/` and `openrouter/` IDs use dots, and names `omp models find` as the check.
4. `python3 scripts/check.py` and `python3 -m unittest scripts/test_check.py` pass.
5. In the next run that starts a builder through Orca, `orca orchestration worker-list` shows it on the `task` model.

## Out of scope
- The model stacks and the README, which already use the right IDs.
- Orca's guide and settings.
- A check that looks model IDs up: the bundle has no code that reads omp's model list.
- Claude Code sessions an ADE starts: Claude Code has no model roles to pass.

## Assumptions
Agreed by the owner on 2026-12-11:
- The line goes in the skill as well as the guide. With the guide alone, every user would have to add the instruction to their own `AGENTS.md`.
- The budget is raised, rather than trimming 26 words elsewhere in `drive-feature`.
- It is built in the planning session, with no issue and no builder.

Decided without asking:
- No ADR: the line names roles only, so [ADR 0009](../adr/0009-the-core-three-skills-by-role.md) holds.
- The line sits in `drive-feature` only, since the orchestrator is the one who starts builders and reviewers.
- Orca's flags are taken from its own help for `orchestration worker-start`, which says omp takes its model roles for `--model`. No worker was started to try them: criterion 5 is confirmed by the next real run, as for any skill change.

## Slices

### 1: The skill, the guide and the budget
The acceptance criteria above.
