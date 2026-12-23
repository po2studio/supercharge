# 0012: Brain manages a read copy of each listed GitHub repo

Status: accepted

## Context
[ADR 0004](0004-brain-sources-per-project.md) scopes search to the project and its listed sources. A folder path leaves every teammate responsible for keeping a checkout current. The [shared index](../guide/brain.md#keeping-documents-true) supplies derived data, not the files that [ADR 0003](0003-the-brain-is-a-folder.md) makes authoritative.

## Decision
Extend the per-project list with `github: owner/repo` for GitHub.com. The repository, not the consuming project or the machine's checkout path, identifies this source. Treat case variants as one repo. A user-managed `path:` remains a different source even if it has the same origin.

Brain owns a disposable read copy under its cache. To avoid a network round trip for every follow-up question, searches share a 15-minute window per repo starting at the last successful sync. Local reads don't extend it. The first search at or after expiry checks the remote default branch and indexes a complete fetched revision. `brain index` forces that check immediately. A failed check invalidates the window and excludes the source with a warning until a sync succeeds. No background sync.

Keep [ADR 0005](0005-agents-keep-documents-true.md)'s consent per project, never in the shared cache. Refreshing files is not permission to write upstream. Only an explicit `update: true` allows the agent's update step to edit and push, in a working copy separate from the read cache.

## Consequences
Projects can share one checkout and index without sharing write consent. Repeat searches within the window stay local, but new commits and access revocations may go unnoticed for up to 15 minutes of use. Private files as well as index data remain on disk until the cache is cleared; losing remote access does not erase local copies. A `path:` source remains the choice for offline search or local edits.
