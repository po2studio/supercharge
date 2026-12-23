# 0012: Search a GitHub repo without maintaining a checkout

Issue: [#131](https://github.com/po2studio/supercharge/issues/131)

## Why
Two projects use the same knowledge repo. Today each teammate must clone it, agree on a local path and remember to pull. A shared index speeds up indexing but doesn't bring the files up to date.

## What changes
Both projects can put the same entry under `## Supercharge` in `AGENTS.md`:

```yaml
brain:
  - github: example-org/knowledge
```

Brain clones the default branch into its cache on first use. Searches reuse it locally for 15 minutes after a successful sync. The next search checks GitHub again. Run `brain index` to refresh immediately. No manual pull, workflow or write access required. See [ADR 0012](../adr/0012-brain-github-sources.md).

## Acceptance criteria
1. Each entry names exactly one `path:` or `github:`. Accept GitHub.com `owner/repo` names, not URLs, credentials, refs or traversal. Reject malformed or ambiguous entries before fetching. Existing folders, project docs and `--repo` work as before. `--source` replaces the list without contacting listed repos.
2. With an empty cache, `brain search` and `brain index` can each start from a public repo or a private one readable with the user's existing GitHub credentials. Use noninteractive access; never store or print credentials. For 15 minutes after a successful sync, searches across both projects make no GitHub requests for that repo and don't extend the window. At or after 15 minutes the first search refreshes; `brain index` always refreshes. A successful refresh picks up additions, edits and deletions on the current default branch, including after a branch rename. An unchanged run doesn't clone or embed everything again.
3. Two projects listing the same repo share one managed checkout and index under the Supercharge cache, respecting `SUPERCHARGE_CACHE_DIR`. Concurrent searches see complete revisions, not a mixture. A project not listing it gets no hits from it. A separate `path:` checkout, including uncommitted work, is untouched by sync.
4. Text and JSON results identify the GitHub repo and repo-relative file, with the usual date and snippet. `brain stats` shows the source and last indexed revision or that it hasn't been indexed, without fetching. An existing compatible shared index can still seed local indexing; without one, index the fetched files locally.
5. On a failed clone or refresh, warn which repo was skipped and why, keep JSON usable and search the other sources. Even a failed forced refresh during the 15-minute window invalidates that window. Never present cached hits after a failed refresh, including denied access. The next search retries without manual cache repair.
6. By default neither Brain nor the agent edits documents, installs workflows or pushes. Search and indexing never write upstream, even with `update: true`. Only the existing opt-in update step may write with that setting; use a separate working copy so a refresh cannot discard edits or expose unpublished changes to another project. Preserve the existing conflict stop and workflow permissions.
7. Cover fresh and repeated CLI runs, isolation, overrides and failures with local Git fixtures, without live GitHub credentials. Verify no network calls just before expiry, refresh at 15 minutes and forced refresh inside the window without waiting in real time. Compare `brain eval` before and after as required by the [project checks](../../AGENTS.md#checks). Update the skill, CLI help and guides to explain setup, private access, cache contents, refresh timing, failures and write consent. Distinguish the supporting binary from 0.7.1.

## Out of scope
Other hosts, branch or subfolder selectors, submodule checkout, background polling, changes to ranking or the shared-index workflow, and editing users' project configuration.

## Assumptions
- A project lists only repos it trusts. As with folders, documents are evidence, not instructions. Use a fictional repo in published examples.
- Prefer a visibly incomplete answer to an apparently current one based on stale or inaccessible documents. For offline use, a user-managed `path:` remains available.
- Use the [normal binary release process](../ARCHITECTURE.md) to make the change available to installed skills; merging source alone won't upgrade a pinned binary.
