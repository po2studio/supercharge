# supercharge-agents, feature 0001: review loops and expensive guarantees (2026-12-06)

`drive-feature` on [po2studio/supercharge-agents](https://github.com/po2studio/supercharge-agents), feature 0001 (an instance set up and configured by chat), on the skills as of `86fa988`, with [ADR 0007](../docs/adr/0007-the-session-decides-which-findings-get-fixed.md) (the session decides which review findings get fixed). The reviewer ran on an OpenAI model. Config at the start: `risk: medium`, `approve: [plan, merge]`. This write-up covers slices 1 and 2.

## Result

- **Slice 1** (the assistant answers its owner on Telegram, within its budget; PR #6): merged after one review and four fix rounds, then a rework after a plan change, then one more review and fix round.
- **Slice 2** (an instance runs on a VM of its own; PR #10): one review and three fix rounds, then a redesign. Open at the time of writing.
- **Four plan changes during the build**, each a docs PR to `main` (#7, #8, #9, #11), a merge of `main` into the feature branch and a message to the active builder: agents never follow instructions in outside content; soft spend caps in the instance with the hard limit at the provider; a daily cap only; project risk lowered to `low`, with feature 0002 (the events agent, which handles hostile web content) kept at `medium`.

Most of the time went on review and fix loops over corner cases, and on guarantees in the plan that proved expensive to build.

## What went wrong

- **Contrived findings were sent back.** At `medium`, "a reachable defect" was read as any state the code can reach: a crash inside a millisecond window, an owner hand-writing YAML type tags, a backup folder with an inherited default ACL, a pre-send write that crosses midnight, old-format data that doesn't exist yet (already out of scope under "don't build compatibility for data that doesn't exist yet"). Each fix added code, and the next check found new corners in it.
- **The rounds had no limit.** The fix check asked whether each fix held *and whether it broke what it touched*, so each fix could raise new findings. "A finding that survives three fixes stops for the human" counts per finding, so new findings restarted the loop.
- **A guarantee that rested on untried third-party behaviour.** The plan promised that no model call would start that could take spend past the cap. That depended on SDK and provider behaviour the ADR itself said hadn't run inside a service. It took three review rounds and two ADR changes: first to soft caps with the hard limit at the provider, then to a daily cap only. Setup's "each choice is tried with one call, within the cap", made before the instance existed, created a second spend record; three rounds later it was redesigned so tests run on the VM through the instance's own gateway.
- **Builders didn't test first.** Both wrote code before their acceptance tests, proved the tests by breaking the code on purpose, and kept the acceptance tests instead of deleting them. The rule has been in `build-slice` unchanged since October.
- **An accepted ADR's body was edited twice**: once by a docs subagent, once on the orchestrator's instruction. `drive-feature`'s finish tells it to fix drift in "PRODUCT, ARCHITECTURE, ADRs, the feature doc".
- **The reviewer refused once.** A re-review brief that described checks on credentials and secrets was refused under the reviewer's cybersecurity policy; the same brief, reworded as a correctness review, went through.

## Changes made afterwards

- [ADR 0008](../docs/adr/0008-one-review-one-fix-pass.md): one review and one fix pass per slice. One rule decides which findings are fixed, the same at every `risk`.
- [Feature 0005](../docs/features/0005-a-smaller-bundle.md): every skill audited line by line and cut to what the pipeline or a real run needs, with this run's surviving recommendations folded into that pass, and a word budget per skill that the check enforces. No fallback was added for reviewer refusals: it happened once.
