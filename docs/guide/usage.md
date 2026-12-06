# Usage

## Setup (once)

Install the skills and [set the models](models.md). That's all: the first request in a project sets it up.

Claude Code needs v2.1.283 or later, where auto mode is the starting permission mode. On an older version, or where auto mode isn't the starting mode, start with `claude --permission-mode auto`. Claude Code is supported but untested: it stays that way until a run in it is written up in [`runs/`](../../runs/).

## Daily use

1. **Start a new session for each request.** The docs carry the context, so a fresh session loses nothing, and it's cheaper and sharper than one that has run for days.
2. **Ask for what you want:** an idea, a bug, a change or a feature, from one line to a full spec, for example `/supercharge the settings title is cut off on narrow screens` or `/supercharge let's explore pricing before we build anything`. Once a project is set up, the agent picks up a change request without the command (plain questions about the code don't need it); the first run in a project needs `/supercharge`; the agent never sets a project up unasked. In a project that isn't set up yet, it first runs `living-docs`: it reads any existing code, writes `AGENTS.md` (with the [config](config.md) block) and the docs, and stops once for you to read them and answer its questions, each with its default; `go` accepts them all. What you write in the docs is binding. Then it takes your request:
   - **Direction open, or you ask to explore:** it brainstorms with you and writes nothing until you settle the direction. "Not now" ends it with nothing written.
   - **New work:** small things are done directly (no issue, no planning stop, but built in a builder subagent and reviewed on a different model); a ticket gets one issue and is built the same way; bigger work gets a feature doc plus one GitHub feature issue that lists the slices as a checklist. The feature doc names its own `risk` with the reason when it differs from the project's, and marks any guarantee that rests on third-party behaviour nobody has run (SDK internals, provider billing, platform limits): the criteria you approve promise only the form that can be checked, and say what would strengthen it; slice 1 may hold a spike with a fallback. The doc reaches `main` on its own PR, which the agent merges without waiting for `merge`.
   - **Planned work** (an issue, a feature doc, "build feature 3, two at a time"): it hands it to `drive-feature` or `build-slice`.
   - **Drifted docs:** it runs `living-docs` in the session.
3. **Do what each stop says.** Answer the questions (`go` accepts the defaults), check the plan if `plan` is in [`approve`](config.md#approve), and approve the PR into `main` with `go`, using the [review pack](#review-packs) it comes with. The agent merges it, and the docs are already current. (`merge` is in `approve` by default; without it the agent merges as soon as CI is green, and for built code once its review has passed.) A feature ends the planning session: start its issue from your ADE, or run `/drive-feature <its URL>`, in a fresh session.

## Building a plan

- **A whole feature:** start the feature issue from your ADE, or run `/drive-feature <feature issue URL or docs/features/NNNN-*.md>`. It builds the slices the plan marks as buildable together in parallel and the rest in dependency order, ticks each slice on the feature issue as it merges into the feature branch, and the final PR closes the feature issue; its report shows the finish checklist ticked, so you can see each step ran. Started again in a fresh session, it skips the slices already done. Add a limit in plain words to check as you go; it then stops after each batch on the feature branch, and `go` starts the next. `build only slice N` builds one slice: its PR says `Part of #N`, and that issue stays open until the final PR closes it.

  ```
  /drive-feature docs/features/0003-csv-export.md build 3 slices, then stop
  /drive-feature docs/features/0003-csv-export.md at most 2 at once
  /drive-feature docs/features/0003-csv-export.md one slice at a time, I'll test each on my phone
  /drive-feature <feature issue URL> build only slice 2
  ```

- **One ticket per session**, for example several side by side: start its issue from your ADE, or run `/build-slice <issue URL>`. A builder subagent builds it, a different model reviews it, and the session relays its stop. Each gets its own PR into `main` that closes its issue, merged on your `go` if `merge` is set.
- **An older feature planned with sub-issues** still builds: its slices are issues labelled `slice` and `feature:NNNN`, each linking to its feature issue. Pick slices the feature doc marks as buildable together. When the last one merges, its stop tells you to start the feature issue, which does only the finish (docs, `living-docs`, status) and whose PR closes it.

After a big change made outside the bundle, run `/living-docs` to bring the docs back in line.

## How a review goes

The builder reports a slice built, with its PR open and CI green, and starts no reviewer. The session (or `drive-feature`, for a feature's builders) does, on a different model, and decides what the builder fixes, since it holds the plan, the criteria and your words; it never sees the diff and fixes nothing itself. There is one review and one fix pass per slice.

- **What goes to the builder** is "a finding that breaks an acceptance criterion, a written rule (`AGENTS.md`, PRODUCT, ARCHITECTURE, an ADR, the feature doc) or a doc the diff made untrue; or one that, in normal use or after an ordinary failure (a crash, a restart, a network error), records wrong data, loses data or stops a user finishing a core flow. A path that needs a rare timing window, unusual hand edits or data that doesn't exist yet is a note." Each finding names what it breaks, where, how to see it and what happens then. Anything else the reviewer noticed is a note too. "No findings" is a valid result. The rule is the same at every [`risk`](config.md#risk), which sets only how readily the agent asks about business rules and how many edge-case tests the builder writes.
- **The builder is sent** the findings that meet that rule, once, and fixes them in one pass, or says why a finding is wrong; the session then decides. No second reviewer looks at the fixes: the review has passed when there's nothing to send, or the fixes are pushed and CI is green on the pushed head. A fix that can't get CI green in three tries stops for you.
- **Nothing merges, and no `slice` or `merge` stop comes, before the review has passed.** The [review pack](#review-packs) shows the code as fixed. The stop or the report lists the findings that weren't fixed and the reviewer's notes, each with its reason.

## Review packs

At every `slice` and `merge` stop (not `spec` or `plan`: nothing is built yet) the agent has the review ready before it pings you, so you don't ask for it:

- **Evidence.** A change with a UI: one screenshot per acceptance criterion, shown inline in the PR (uploaded with `gh --attach`, gh 2.99 or later; no image is committed). A change with no UI: the exact commands and their real output. A change with no runtime: how the diff meets the criteria, with nothing to try or log in to. A feature's final PR gets fresh evidence on the feature branch once every slice is merged. Without a GitHub remote, or with an older `gh`, the screenshots are files outside the repo and the stop lists their paths (with an old `gh` it also says to update).
- **Where to try it,** the first that exists: this PR's preview deploy (the stop waits until it's live), a staging site the docs name, or the exact local commands, offline on the fakes with sample data. Nothing new is set up.
- **Numbered test steps** written from the acceptance criteria.
- **A login,** printed in the chat stop only, when the agent made the account itself: local sample data, or a preview or staging site it can sign up on. Otherwise the stop says to use your own account. A login never appears in a PR, issue, commit or doc.

`living-docs` records a short "How to review" in `AGENTS.md` (the preview URL pattern or local run command, and how a test login is made, never the credentials) so later builders reuse it. Beyond its commands, conventions, config block, "How to review" and links, it keeps `AGENTS.md` free of a repo map and of anything the README or the linked docs already say, since every session loads it.

## Issues

Every issue the bundle creates starts with the command that builds it, so you can start work from your ADE's issue list. It reads for you first, then the builder:

- **A ticket:** why (the problem and who has it), what changes for them, acceptance criteria (what you can observe), how to check it, what's out of scope, and last what it touches. Titles state the outcome.
- **A feature:** one issue, no sub-issues: the why, what changes, its slices as a checklist of outcome titles in build order, and a link to the feature doc, which holds each slice's criteria. `drive-feature` ticks a slice once it's merged into the feature branch, so the issue shows how far the feature is.

To change the format, put your own `docs/issue-template.md` in the project (in the folder [`docs`](config.md#docs) names): it replaces the default, `skills/supercharge/issue-template.md`, whole. Every issue still starts with the build command, a ticket has acceptance criteria, and a feature issue has the slice checklist, links its doc and copies no criteria.

Filter the list with `is:open label:feature` for the features, or `is:open label:ready-for-agent -label:slice` for everything you can start.
