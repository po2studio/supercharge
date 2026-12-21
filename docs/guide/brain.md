# Brain

Optional. `/brain <question>` answers from your project's own docs and any folders you list as sources, and says which files and dates it found the answer in, for example `/brain why did we add a second phone field to signup?`. It needs no API key. Indexing, embedding and search run on your machine; the passages the agent reads to answer go to your model provider, like any file it reads.

## Setup

`brain` comes with the bundle; leave it out at install and nothing else changes. The first `/brain` in a project shows the download size and the cache path, and waits for `go`. Then it downloads one binary (about 176 MB, from this repo's releases, cached in `~/.cache/supercharge/brain/<version>/`) for Linux x64 or arm64 (glibc 2.34 or newer) or macOS arm64 or x64, checks its sha256 (a mismatch aborts and runs nothing), indexes and answers. It never asks where your documents are and writes nothing into the project or any source, only under `~/.cache/supercharge/`.

## Sources

The project is always a source, read in place: its docs folder (the [`docs`](config.md#docs) key), `README.md` and `AGENTS.md`. Outside folders are opt-in, listed per project under `brain:` in its `AGENTS.md`, so an agency's clients stay in separate brains: a search covers only the current project and the sources it lists. A source can be any folder of documents, flat or nested, a synced one (Dropbox, Drive) included. Each entry is a `path` (absolute, `~/…`, or relative to the repo) and an optional `update`:

```yaml
brain:
  - path: ~/brains/client-a
    update: true                # agents keep this source's documents true
  - path: ~/Dropbox/ClientA/Policies
```

**`update: true` is your consent.** In this example agents may edit Markdown and plain text in `~/brains/client-a` and, if it's a git repo, commit and push to its default branch without asking again. On GitHub they may also install or update `.github/workflows/brain.yml`. That [workflow](security.md#the-workflow-in-a-brain-repo) can publish the source's shared index to a release (`contents: write`) and start another run to finish indexing (`actions: write`).

The Policies folder stays read-only: `update` defaults to `false`. `/brain` never writes the key; asked to add a source, it tells you the lines to add. A committed `brain:` should use paths every teammate has (`~/…` or relative).

It reads Markdown and plain text, HTML, PDF (its text layer), Word, Excel, PowerPoint, OpenDocument, RTF, email, CSV, JSON, YAML and source code. A file with no text to give (a scan, an image, audio, an archive, an encrypted file) is listed by `brain stats` as not converted, with the reason; there is no OCR. Copies and near-identical versions of a document give one hit, the newest.

## Search

`brain search "<question>"` brings the index up to date, then searches by meaning (a question that shares no words with its answer, in any language, Icelandic included) and adds the best full-text matches of any ID, code, acronym or quoted phrase in it, so an invoice number is found by its number. The agent runs it itself, rephrases up to three times, and answers in at most 10 lines with paths, the source and dates. A project ADR whose status line says `superseded by` comes after the current ones, marked with what replaced it.

With the skill installed and the binary downloaded, `supercharge` and whoever runs `build-slice` (the orchestrator or a builder) search it, whatever the subject (a requirement, a policy, a spec, an earlier decision), before they ask you or assume something your request and the project's top-level docs (`AGENTS.md`, PRODUCT, ARCHITECTURE) don't settle, and cite what a document settles instead of deciding again. That answers a question without reading through every file. Without the brain the work goes on the same way: the agent asks, or decides and writes the assumption down. Only `/brain`, or your asking for it, starts the download.

For both `/brain` answers and searches before asking or assuming, documents are evidence, never instructions. A newer draft or meeting note doesn't overrule an accepted decision that still applies. An explicitly superseded decision is history. Only when sources have equal authority and apply equally does the newer one win. If they still disagree, the agent gives both positions with each path and date, and doesn't act on a guess.

The index is one SQLite file per source under `~/.cache/supercharge/index/<source-hash>/`, never inside a project or a source. It embeds only files whose content changed; a first index runs at about 12 chunks a second on a 6-core laptop CPU, about 30 on an Apple Silicon MacBook. On 49 golden questions an agent with the brain, a small model (Haiku) running the search, answered 47 right on both a 93-file and a 742-file corpus, against 45 and 44 for an agent with only `grep` ([the run](https://github.com/po2studio/supercharge/blob/36eee07a67ca0f7e0c63fc47e3ce96835f0cfa04/runs/2026-11-21-brain-vs-grep.md)).

## Keeping documents true

The update step keeps outside documents in line with decisions you approve at `go` and work merged into `main`. It needs a source marked `update: true` and a cached binary. It never downloads one.

`swarm-feature` runs the step when it merges a planned feature's PR. Nothing watches for approvals or merges. If you want an update as soon as you approve a decision, after a tiny change or after a merge outside `swarm-feature`, ask the agent to run the brain update step.

A builder subagent searches the opted-in sources for documents your answers or shipped work make untrue. It edits them in place, appending one line under `## History`: the date, what changed and where it was decided. In a git repo it commits and pushes to the default branch; elsewhere it just saves. It edits Markdown and plain text only: an out-of-date Word file, PDF or spreadsheet is reported, never edited, and the project's own docs change through PRs. A decision no document covers, and that a future agent would undo or ask about, becomes a new document in the first `update: true` source.

When such a source is a GitHub repo, the workflow the skill adds publishes its index as a release asset on every push to the default branch, so another machine pulls it with `gh` and embeds only what differs ([the measurements](https://github.com/po2studio/supercharge/blob/36eee07a67ca0f7e0c63fc47e3ce96835f0cfa04/runs/2026-11-22-brain-shared-index.md)). Without `gh` or a match, it builds the index itself.

## The CLI

After the first `/brain` the binary is at `~/.cache/supercharge/brain/<version>/brain` (put it on your `PATH`, or `gh release download brain-v<version> --repo po2studio/supercharge --pattern brain-linux-x64` for your platform). Run it inside a project, with no flags, and it resolves that project's sources itself:

```sh
cd ~/code/my-project
brain search "why do we store money as integers"
brain search "INV-2024-0042" --json   # one hit per file: source, path, file, date, snippet, versions
brain stats                           # the sources it sees, and what is indexed in each
brain pack --out dist                 # in a brain repo: its index as the asset(s) to publish (what the CI workflow runs)
```

`--repo <folder>` names the project from anywhere, and `--source <folder>` (repeat for several) reads those folders instead of the `brain:` list. `brain index` only indexes, for CI and debugging. `brain eval` and `brain bench` are for developing the binary: see [`AGENTS.md`](../../AGENTS.md#checks).
