//! The cache owns a detached read copy of each listed GitHub repo.

use anyhow::{bail, Context, Result};
use std::{
    fs,
    io::{self, Write},
    path::Path,
    process::{Command, Stdio},
    time::{Duration, SystemTime},
};

const FRESH_FOR: Duration = Duration::from_secs(900);
const DEFAULT_REF: &str = "refs/brain/default";

/// Returns the full checked-out commit and whether this call fetched it.
/// `repo` is validated by the caller, which holds the checkout's lock through indexing.
pub fn refresh(repo: &str, root: &Path, force: bool) -> Result<(String, bool)> {
    refresh_with(repo, root, force, SystemTime::now(), || Command::new("git"))
}

fn refresh_with(
    repo: &str,
    root: &Path,
    force: bool,
    now: SystemTime,
    git: impl Fn() -> Command,
) -> Result<(String, bool)> {
    let stamp = root.with_file_name("last-sync");
    let git_dir = root.join(".git");
    let previous = match last_sync(root, &git_dir, &stamp) {
        Some((revision, synced))
            if !force && now.duration_since(synced).is_ok_and(|age| age < FRESH_FOR) =>
        {
            return Ok((revision, false));
        }
        previous => previous,
    };

    // Invalidate even a still-fresh checkout before a forced attempt. No later error may
    // give a search permission to use it.
    remove_if_present(&stamp).context("cannot invalidate GitHub checkout freshness")?;

    let local = || command(git(), root, &git_dir, false);
    let mut recover = false;
    if previous.is_none() {
        recover = is_directory(root)?;
        if !recover {
            fs::create_dir(root).context("cannot create managed GitHub checkout")?;
        }
        if is_directory(&git_dir)? {
            // Only Brain writes here, under sync.lock. A killed Git process may have
            // left its own lock between invalidating the stamp and finishing checkout.
            for name in ["index.lock", "HEAD.lock", "refs/brain/default.lock"] {
                remove_if_present(&git_dir.join(name))?;
            }
        }
        if !git_dir.join("HEAD").is_file() {
            run(
                local(),
                &["init", "--quiet", "--template="],
                "initialize the checkout",
            )?;
        }
    }

    // Fetching HEAD directly follows renames and force updates without a separate
    // default-branch lookup. Retain history for Brain's file dates, but not tags.
    let url = format!("https://github.com/{repo}.git");
    run(
        command(git(), root, &git_dir, true),
        &[
            "fetch",
            "--no-tags",
            "--no-recurse-submodules",
            "--no-write-fetch-head",
            "--no-auto-gc",
            "--",
            &url,
            &format!("+HEAD:{DEFAULT_REF}"),
        ],
        "fetch the GitHub default branch",
    )
    .context("GitHub refresh failed (check connectivity and repository access)")?;

    let output = run(
        local(),
        &[
            "rev-parse",
            "--verify",
            &format!("{DEFAULT_REF}^{{commit}}"),
        ],
        "read the fetched revision",
    )?;
    let revision = String::from_utf8(output)?;
    let revision = revision.trim();
    if !is_sha(revision) {
        bail!("Git returned an invalid fetched revision");
    }
    if previous.as_ref().is_none_or(|(old, _)| old != revision) {
        run(
            local(),
            &[
                "checkout",
                "--quiet",
                "--detach",
                "--force",
                "--no-recurse-submodules",
                revision,
            ],
            "check out the fetched revision",
        )?;
        if recover {
            // An interrupted checkout can leave files that are not in the current tree.
            run(local(), &["clean", "-ffdxq"], "clean the managed checkout")?;
        }
    }

    fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(stamp)
        .and_then(|mut file| file.write_all(revision.as_bytes()))
        .context("cannot record GitHub checkout freshness")?;
    Ok((revision.to_owned(), true))
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

/// Read history from the managed repo, never from a caller's worktree or Git hook.
pub fn history(root: &Path) -> Command {
    command(Command::new("git"), root, &root.join(".git"), false)
}

fn is_sha(revision: &str) -> bool {
    matches!(revision.len(), 40 | 64) && revision.bytes().all(|b| b.is_ascii_hexdigit())
}

fn last_sync(root: &Path, git_dir: &Path, stamp: &Path) -> Option<(String, SystemTime)> {
    let meta = fs::symlink_metadata(stamp).ok()?;
    if !meta.is_file() || !is_directory(root).ok()? || !is_directory(git_dir).ok()? {
        return None;
    }
    let revision = fs::read_to_string(stamp).ok()?;
    let head = fs::read_to_string(git_dir.join("HEAD")).ok()?;
    (head.trim() == revision && is_sha(&revision)).then_some((revision, meta.modified().ok()?))
}

fn is_directory(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => Ok(true),
        Ok(_) => bail!(
            "managed GitHub checkout path is not a directory: {}",
            path.display()
        ),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e).with_context(|| format!("cannot inspect {}", path.display())),
    }
}

fn command(mut git: Command, root: &Path, git_dir: &Path, fetch: bool) -> Command {
    // In particular, never inherit the invoking worktree or its index or objects.
    for key in [
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_ATTR_SOURCE",
        "GIT_COMMON_DIR",
        "GIT_CONFIG",
        "GIT_CURL_VERBOSE",
        "GIT_DIR",
        "GIT_GRAFT_FILE",
        "GIT_IMPLICIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_NAMESPACE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_PREFIX",
        "GIT_REPLACE_REF_BASE",
        "GIT_SHALLOW_FILE",
        "GIT_WORK_TREE",
    ] {
        git.env_remove(key);
    }
    for key in [
        "GIT_TRACE",
        "GIT_TRACE_CURL",
        "GIT_TRACE_PACKET",
        "GIT_TRACE_PACKFILE",
        "GIT_TRACE_PACK_ACCESS",
        "GIT_TRACE_PERFORMANCE",
        "GIT_TRACE_SETUP",
        "GIT_TRACE_SHALLOW",
        "GIT_TRACE_FSMONITOR",
        "GIT_TRACE_REFS",
        "GIT_TRACE2",
        "GIT_TRACE2_EVENT",
        "GIT_TRACE2_PERF",
    ] {
        git.env(key, "0");
    }
    git.current_dir(root.parent().expect("managed checkout has a parent"))
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ASKPASS", "/bin/false")
        .env("SSH_ASKPASS", "/bin/false")
        .env("GCM_INTERACTIVE", "never")
        .env("GH_PROMPT_DISABLED", "1")
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .stdin(Stdio::null())
        .args([
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "core.fsmonitor=false",
            "--git-dir",
        ])
        .arg(git_dir)
        .arg("--work-tree")
        .arg(root);
    if fetch {
        // Keep the user's Git credentials and URL configuration for the network only.
        // Honor GitHub HTTPS-to-SSH rewrites without prompting or accepting new host keys.
        git.env(
            "GIT_SSH_COMMAND",
            "ssh -oBatchMode=yes -oStrictHostKeyChecking=yes",
        )
        .args([
            "-c",
            "protocol.allow=never",
            "-c",
            "protocol.https.allow=always",
            "-c",
            "protocol.ssh.allow=always",
        ]);
    } else {
        git.env_remove("GIT_CONFIG_COUNT")
            .env_remove("GIT_CONFIG_PARAMETERS")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_ATTR_NOSYSTEM", "1")
            .args(["-c", "core.attributesFile=/dev/null"]);
    }
    git
}

fn run(mut git: Command, args: &[&str], action: &str) -> Result<Vec<u8>> {
    // A credential helper, proxy or rewritten URL may put secrets in diagnostics.
    let out = git
        .args(args)
        .stderr(Stdio::null())
        .output()
        .with_context(|| format!("cannot run Git to {action}"))?;
    if !out.status.success() {
        bail!("Git could not {action} ({})", out.status);
    }
    Ok(out.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs::{self, File, FileTimes},
        path::PathBuf,
    };
    use tempfile::TempDir;

    const REPO: &str = "example/knowledge";

    struct Fixture {
        temp: TempDir,
        remote: PathBuf,
        root: PathBuf,
        config: PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            let temp = tempfile::tempdir().unwrap();
            let remote = temp.path().join("remotes/example/knowledge.git");
            fs::create_dir_all(&remote).unwrap();
            let root = temp.path().join("cache/checkout");
            fs::create_dir(root.parent().unwrap()).unwrap();
            let config = temp.path().join("gitconfig");
            let fixture = Self {
                temp,
                remote,
                root,
                config,
            };
            fixture.local(&["config", "--global", "user.name", "Tester"]);
            fixture.local(&["config", "--global", "user.email", "test@example.com"]);
            fixture.local(&[
                "config",
                "--global",
                &format!(
                    "url.file://{}/remotes/.insteadOf",
                    fixture.temp.path().display()
                ),
                "https://github.com/",
            ]);
            fixture.local(&["init", "-q", "--template=", "-b", "main"]);
            fs::write(fixture.remote.join("old.md"), "first edition").unwrap();
            fixture.local(&["add", "old.md"]);
            fixture.local(&["commit", "-qm", "initial"]);
            fixture
        }

        fn git(&self) -> Command {
            let mut git = Command::new("git");
            git.env_clear()
                .env("PATH", std::env::var_os("PATH").unwrap())
                .env("HOME", self.temp.path())
                .env("GIT_CONFIG_GLOBAL", &self.config)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_ALLOW_PROTOCOL", "file");
            git
        }

        fn local(&self, args: &[&str]) -> String {
            let out = self
                .git()
                .current_dir(&self.remote)
                .args(args)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{:?}: {}",
                args,
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8(out.stdout).unwrap().trim().to_owned()
        }

        fn stamp(&self) -> PathBuf {
            self.root.with_file_name("last-sync")
        }

        fn sync(&self, force: bool, now: SystemTime) -> Result<(String, bool)> {
            refresh_with(REPO, &self.root, force, now, || self.git())
        }

        fn sync_now(&self, force: bool) -> Result<(String, bool)> {
            self.sync(force, SystemTime::now())
        }
    }

    #[test]
    fn stays_local_at_899_seconds_but_refreshes_at_900() {
        let f = Fixture::new();
        let original = f.local(&["rev-parse", "HEAD"]);
        assert_eq!(f.sync_now(false).unwrap(), (original.clone(), true));
        let synced = SystemTime::UNIX_EPOCH + Duration::from_secs(100_000);
        File::open(f.stamp())
            .unwrap()
            .set_times(FileTimes::new().set_modified(synced))
            .unwrap();
        let offline = f.remote.with_extension("offline");
        fs::rename(&f.remote, &offline).unwrap();
        assert_eq!(
            f.sync(false, synced + Duration::from_secs(899)).unwrap(),
            (original.clone(), false)
        );
        assert_eq!(fs::metadata(f.stamp()).unwrap().modified().unwrap(), synced);
        assert!(f.sync(false, synced + Duration::from_secs(900)).is_err());
        assert!(!f.stamp().exists());
        fs::rename(&offline, &f.remote).unwrap();
        assert_eq!(f.sync_now(false).unwrap(), (original, true));
    }

    #[test]
    fn failed_forced_refresh_invalidates_fresh_checkout_and_retries() {
        let f = Fixture::new();
        let (original, _) = f.sync_now(false).unwrap();
        let offline = f.remote.with_extension("offline");
        fs::rename(&f.remote, &offline).unwrap();
        assert!(f.sync_now(true).is_err());
        assert!(!f.stamp().exists());
        assert!(f.sync_now(false).is_err());
        assert_eq!(
            fs::read_to_string(f.root.join("old.md")).unwrap(),
            "first edition"
        );
        fs::rename(&offline, &f.remote).unwrap();
        fs::write(f.root.join("leftover.md"), "interrupted checkout").unwrap();
        assert_eq!(f.sync_now(false).unwrap(), (original, true));
        assert!(!f.root.join("leftover.md").exists());
    }

    #[test]
    fn interrupted_fetch_and_checkout_do_not_require_manual_lock_cleanup() {
        let f = Fixture::new();
        f.sync_now(false).unwrap();
        fs::remove_file(f.stamp()).unwrap();
        for lock in ["index.lock", "refs/brain/default.lock", "HEAD.lock"] {
            fs::write(f.root.join(".git").join(lock), "").unwrap();
        }
        fs::write(f.remote.join("old.md"), "next revision").unwrap();
        f.local(&["commit", "-qam", "new revision"]);
        f.sync_now(false).unwrap();
        assert_eq!(
            fs::read_to_string(f.root.join("old.md")).unwrap(),
            "next revision"
        );
    }

    #[test]
    fn fetches_current_default_branch_even_when_history_is_replaced() {
        let f = Fixture::new();
        let (original, _) = f.sync_now(false).unwrap();
        f.local(&["checkout", "--orphan", "replacement"]);
        f.local(&["rm", "-f", "old.md"]);
        fs::write(f.remote.join("new.md"), "replacement").unwrap();
        f.local(&["add", "new.md"]);
        f.local(&["commit", "-qm", "replacement"]);
        f.local(&["branch", "-D", "main"]);
        let replacement = f.local(&["rev-parse", "HEAD"]);
        assert_ne!(original, replacement);
        assert_eq!(f.sync_now(true).unwrap(), (replacement.clone(), true));
        assert!(!f.root.join("old.md").exists());
        assert_eq!(
            fs::read_to_string(f.root.join("new.md")).unwrap(),
            "replacement"
        );
        assert_eq!(f.sync_now(true).unwrap(), (replacement, true));
    }

    #[test]
    fn excludes_repo_environment_hooks_filters_and_submodules() {
        let f = Fixture::new();
        let (initial, _) = f.sync_now(false).unwrap();
        f.local(&["checkout", "-B", "renamed"]);
        fs::write(f.remote.join(".gitattributes"), "*.md filter=fixture\n").unwrap();
        fs::write(
            f.remote.join(".gitmodules"),
            "[submodule \"nested\"]\n\tpath = nested\n\turl = file:///nonexistent\n",
        )
        .unwrap();
        f.local(&["add", ".gitattributes", ".gitmodules"]);
        f.local(&[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("160000,{initial},nested"),
        ]);
        fs::write(f.remote.join("old.md"), "second edition").unwrap();
        f.local(&["add", "old.md"]);
        f.local(&["commit", "-qm", "with submodule and filter"]);
        let new = f.local(&["rev-parse", "HEAD"]);
        f.local(&[
            "config",
            "--global",
            "filter.fixture.smudge",
            "echo filtered",
        ]);
        f.local(&["config", "--global", "submodule.recurse", "true"]);

        let hooks = f.root.join(".git/hooks");
        fs::create_dir_all(&hooks).unwrap();
        let hook = hooks.join("post-checkout");
        fs::write(&hook, "#!/bin/sh\nexit 42\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&hook, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let other_index = f.temp.path().join("other-index");
        fs::write(f.remote.join("old.md"), "unpublished work").unwrap();
        let result = refresh_with(REPO, &f.root, true, SystemTime::now(), || {
            let mut git = f.git();
            git.env("GIT_DIR", f.remote.join(".git"))
                .env("GIT_WORK_TREE", &f.remote)
                .env("GIT_INDEX_FILE", &other_index);
            git
        })
        .unwrap();
        assert_eq!(result, (new.clone(), true));
        assert!(!other_index.exists());
        assert!(!f.root.join("nested/.git").exists());
        assert_eq!(
            fs::read_to_string(f.root.join("old.md")).unwrap(),
            "second edition"
        );
        assert_eq!(
            fs::read_to_string(f.remote.join("old.md")).unwrap(),
            "unpublished work"
        );
        assert_eq!(f.local(&["rev-parse", "HEAD"]), new);
        let history = run(
            command(f.git(), &f.root, &f.root.join(".git"), false),
            &["rev-parse", "HEAD^"],
            "verify parent in the fetched history",
        )
        .unwrap();
        assert_eq!(String::from_utf8(history).unwrap().trim(), initial);
    }

    #[test]
    fn failed_initial_fetch_does_not_disclose_or_store_rewritten_url() {
        let f = Fixture::new();
        const SECRET: &str = "credential-sentinel";
        let trace = f.temp.path().join("git-trace");
        let err = refresh_with(REPO, &f.root, false, SystemTime::now(), || {
            let mut git = f.git();
            git.env("GIT_TRACE", &trace)
                .env("GIT_TRACE2_EVENT", &trace)
                .env("GIT_CONFIG_COUNT", "1")
                .env(
                    "GIT_CONFIG_KEY_0",
                    format!("url.file:///nonexistent/{SECRET}.insteadOf"),
                )
                .env(
                    "GIT_CONFIG_VALUE_0",
                    format!("https://github.com/{REPO}.git"),
                );
            git
        })
        .unwrap_err();
        assert!(!format!("{err:#}").contains(SECRET));
        assert!(!trace.exists());
        assert!(!f.stamp().exists());
        assert!(!fs::read_to_string(f.root.join(".git/config"))
            .unwrap()
            .contains(SECRET));
        assert!(!f.root.join(".git/FETCH_HEAD").exists());
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinked_checkout_and_git_directory() {
        use std::os::unix::fs::symlink;
        let f = Fixture::new();
        symlink(&f.remote, &f.root).unwrap();
        assert!(f.sync_now(true).is_err());
        fs::remove_file(&f.root).unwrap();
        fs::create_dir(&f.root).unwrap();
        symlink(f.remote.join(".git"), f.root.join(".git")).unwrap();
        assert!(f.sync_now(true).is_err());
        assert!(!f.stamp().exists());
        assert_eq!(f.local(&["symbolic-ref", "HEAD"]), "refs/heads/main");
    }
}
