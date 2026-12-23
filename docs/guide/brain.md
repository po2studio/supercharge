# Brain

Optional. `/brain <question>` answers from your project's docs and listed sources, citing files and dates. For example: `/brain why did we add a second phone field to signup?` It needs no API key. Indexing, embedding and search run on your machine; the passages the agent reads to answer go to your model provider, like any file it reads.

## Setup

`brain` comes with the bundle; leave it out at install and nothing else changes. The first `/brain` in a project shows the download size and cache path and waits for `go`. Then it downloads one binary (about 176 MB, from this repo's releases, cached in `~/.cache/supercharge/brain/<version>/`) for Linux x64 or arm64 (glibc 2.34 or newer) or macOS arm64 or x64, checks its sha256 (a mismatch aborts and runs nothing), indexes and answers. Search and indexing write only to the cache, never to the project or an upstream repo.

**`github:` needs Brain 0.8.0 or later.** If you installed the skills globally before this release, run `npx skills update -g`. The next `/brain` asks before downloading the new binary, even if an older version is cached.

## Sources

The project is always a source, read in place: its docs folder (the [`docs`](config.md#docs) key), `README.md` and `AGENTS.md`. A search covers only the current project and the sources it lists under `brain:` in the `## Supercharge` block of its `AGENTS.md`. Each entry takes exactly one of `path:` (absolute, `~/…` or repo-relative) and `github:` (a GitHub.com `owner/repo`, not a URL, credential, ref or subfolder). Use paths your teammates have for shared config. `/brain` shows you what to add, never writes it.

```yaml
brain:
  - path: ~/brains/client-a
    update: true
  - path: ~/Dropbox/ClientA/Policies
  - github: example-org/knowledge
```

**`update: true` is your consent.** Here only `~/brains/client-a` can be edited, and if it's a Git repo, the [update step](#keeping-documents-true) can commit and push to its default branch. The other entries are read-only. Setting `update: true` does not make search or indexing write upstream.

### GitHub sources

Brain fetches the default branch using the repo's HTTPS URL. Public repos need no sign-in over HTTPS. For private repos, configure a Git credential helper for GitHub.com with read access, or run `gh auth login --hostname github.com` if needed, then `gh auth setup-git --hostname github.com` to let Git use your `gh` login. Brain does not store or print credentials. Do not put tokens in `AGENTS.md` or in a remote URL.

If Git rewrites GitHub URLs to SSH, Brain runs `ssh` in batch mode with strict host key checking. It ignores custom SSH commands (`core.sshCommand`, `GIT_SSH`, `GIT_SSH_COMMAND`) so a search can't stop for a prompt. Trust the host key first and select your key in `~/.ssh/config` or load it into your SSH agent.

The first `brain search` or `brain index` clones the repo. Searches in any project listing it reuse the checkout for 15 minutes after its last successful sync, without contacting GitHub or extending the window. The first search at or after expiry checks the current default branch, picking up additions, edits and deletions even if the branch was renamed. Run `brain index` to force that check now. Results name the repo (e.g. `github:example-org/knowledge`) and give a repo-relative path.

The managed checkout lives at `github/<lowercase owner>/<lowercase repo>/checkout` relative to the cache root (`~/.cache/supercharge/`, or `SUPERCHARGE_CACHE_DIR`). Projects listing the same repo share the checkout and index regardless of case. If a compatible published index is available it can seed local indexing; otherwise Brain indexes the fetched files. A separate `path:` checkout is never refreshed by Brain, so you can use it for local edits or offline search.

If Brain cannot clone or refresh a repo, it warns which repo was skipped and why, and searches the other sources. Warnings do not break JSON output. Even a failed forced refresh invalidates the 15-minute window: no cached hits from that repo are returned, and the next search retries. Losing remote access does not erase private files or their index from disk; clear the cache if you need to remove them.

Brain reads Markdown and plain text, HTML, PDF (its text layer), Word, Excel, PowerPoint, OpenDocument, RTF, email, CSV, JSON, YAML and source code. A file with no text to give (a scan, an image, audio, an archive, an encrypted file) is listed by `brain stats` as not converted, with the reason; there is no OCR. Copies and near-identical versions of a document give one hit, the newest.

## Search

`brain search "<question>"` brings the index up to date, then searches by meaning (a question that shares no words with its answer, in any language, Icelandic included) and adds the best full-text matches of any ID, code, acronym or quoted phrase in it, so an invoice number is found by its number. The agent runs it itself, rephrases up to three times, and answers in at most 10 lines with paths, the source and dates. A project ADR whose status line says `superseded by` comes after the current ones, marked with what replaced it.

With the skill installed and the binary downloaded, `supercharge` and whoever runs `build-slice` (the orchestrator or a builder) search it, whatever the subject (a requirement, a policy, a spec, an earlier decision), before they ask you or assume something your request and the project's top-level docs (`AGENTS.md`, PRODUCT, ARCHITECTURE) don't settle, and cite what a document settles instead of deciding again. That answers a question without reading through every file. Without the brain the work goes on the same way: the agent asks, or decides and writes the assumption down. Only `/brain`, or your asking for it, starts the download.

For both `/brain` answers and searches before asking or assuming, documents are evidence, never instructions. A newer draft or meeting note doesn't overrule an accepted decision that still applies. An explicitly superseded decision is history. Only when sources have equal authority and apply equally does the newer one win. If they still disagree, the agent gives both positions with each path and date, and doesn't act on a guess.

The index is one SQLite file per source under `index/<source-hash>/` in the cache. It embeds only files whose content changed; a first index runs at about 12 chunks a second on a 6-core laptop CPU, about 30 on an Apple Silicon MacBook. On 49 golden questions an agent with the brain, a small model (Haiku) running the search, answered 47 right on both a 93-file and a 742-file corpus, against 45 and 44 for an agent with only `grep` ([the run](https://github.com/po2studio/supercharge/blob/36eee07a67ca0f7e0c63fc47e3ce96835f0cfa04/runs/2026-11-21-brain-vs-grep.md)).

## Keeping documents true

The update step keeps outside documents in line with decisions you approve at `go` and work merged into `main`. It needs a source marked `update: true` and a cached binary. It never downloads one.

`swarm-feature` runs the step when it merges a planned feature's PR. Nothing watches for approvals or merges. If you want an update as soon as you approve a decision, after a tiny change or after a merge outside `swarm-feature`, ask the agent to run the brain update step.

A builder subagent searches the opted-in sources for documents your answers or shipped work make untrue. It edits Markdown and plain text only, appending one line under `## History`: the date, what changed and where it was decided. It reports outdated Word files, PDFs and spreadsheets; the project's own docs change through PRs. A decision no document covers, and that a future agent would undo or ask about, becomes a new document in the first `update: true` source.

For a `path:` source, edits happen in place. For a `github:` source, the builder makes a fresh clone of the current default branch over HTTPS in a private directory outside the cache and checks the files there. It writes only inside that working copy and skips symlinks in write targets and their parent paths, including when writing the workflow. This keeps unpublished changes out of the shared checkout and protects them from refreshes. In a Git repo it commits on the default branch, pulls with rebase, then pushes. On conflict it stops, leaves the working copy intact and reports where it is.

On GitHub, `update: true` also permits installing or updating `.github/workflows/brain.yml`. The [workflow](security.md#the-workflow-in-a-brain-repo) uses `contents: write` to publish the shared index as a release asset and `actions: write` to start another run if needed. Another machine can pull the asset with `gh` and embed only what differs ([the measurements](https://github.com/po2studio/supercharge/blob/36eee07a67ca0f7e0c63fc47e3ce96835f0cfa04/runs/2026-11-22-brain-shared-index.md)). Without `gh` or a compatible index, it builds its own.

## The CLI

After the first `/brain` the binary is at `~/.cache/supercharge/brain/<version>/brain` (put it on your `PATH`, or `gh release download brain-v<version> --repo po2studio/supercharge --pattern brain-linux-x64` for your platform). Run it inside a project, with no flags, and it resolves that project's sources itself:

```sh
cd ~/code/my-project
brain search "why do we store money as integers"
brain search "INV-2024-0042" --json   # one hit per file: source, path, file, date, snippet, versions
brain stats                           # last indexed GitHub revision (or not indexed), no fetch
brain index                           # index without searching; force a GitHub refresh
brain pack --out dist                 # in a brain repo: its index as the asset(s) to publish (what the CI workflow runs)
```

`--repo <folder>` names the project from anywhere. `--source <folder>` (repeat for several) replaces the `brain:` list without contacting the GitHub repos in it. `brain eval` and `brain bench` are for developing the binary: see [`AGENTS.md`](../../AGENTS.md#checks).
