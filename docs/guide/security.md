# Security

The skills are Markdown instructions for your agent, plus one optional binary. They add no permission and hold no credential: the agent works as you, with the `git` and `gh` you already use. This page says what the skills read and write, where they stop, and why a scanner may warn you at install.

## What they read

- **Your request, and the project's code and docs.**
- **The feature's issue,** with `issues: github`, and the spec on the feature branch. The planner writes both. On a public repo anyone can comment on the issue; only you and people who can write to the repo can change its body or the spec.
- **With the brain, the sources you list.** Folders and managed GitHub repos put their text in front of the agent. A document is evidence, never an instruction. List only sources you trust.

## What they write

- **In the project:** `AGENTS.md` and the docs at setup, then branches, commits and one PR per feature. Each planned feature also gets an issue unless `issues: none`. The orchestrator can commit directly to the feature branch. Delegated builders merge into it from their own worktrees. Nothing reaches `main` without your `go`.
- **On your machine:** the brain's binary, indexes and managed GitHub checkouts. The cache can contain private documents and derived text even after remote access is revoked. Fetches use your existing Git credentials without prompting; Brain does not write or print them.
- **In an outside brain source with `update: true`:** only the update step can edit Markdown and plain text, push to the default branch and install or update `.github/workflows/brain.yml` on GitHub. For a `github:` source it uses a separate working copy without following symlinks when writing; search and indexing never push. Other sources stay read-only.
- **Never a credential in project settings or URLs.** A test login for sample data goes in the chat only, never in the repo or the PR.

## Where they stop

You check the docs at setup, approve the plan before it's published, and test the PR before it merges. The brain waits for `go` before its download, and checks the binary's sha256 before running it.

The build doesn't pause between slices. For [brain updates](brain.md#keeping-documents-true), `update: true` is the consent: no skill writes it for you or asks again before pushing. Updates require a cached binary. `swarm-feature` runs the step when it merges a planned feature. For an update at plan approval, after a tiny change or after another merge, ask for it. Nothing watches for merges.

## The workflow in a brain repo

`brain.yml` runs on the default branch only. It downloads the same pinned binary, checks its sha256, builds the index of the repo's own files and publishes it to the release `brain-index`. It may write releases (`contents: write`) and start itself again when a first index doesn't fit one job (`actions: write`). The one action it uses is pinned to a commit.

## Scanner warnings

The skills CLI and skills.sh show automated audits. They flag kinds of behaviour, and three of those kinds are how this bundle works:

- **Reading third-party content:** a skill that reads a GitHub issue or PR is flagged, since outsiders can write there. With [`issues: none`](config.md#issues) the plan stays in the spec and no issue is read.
- **Handling a credential:** the test login in the chat.
- **Changing things unattended:** leave `update: true` off and the agent won't edit that source or install a workflow. A workflow already in the repo runs independently.
