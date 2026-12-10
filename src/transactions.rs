//! Filesystem commit boundary for validated multi-module changes.

use std::{collections::BTreeMap, fs, io, io::Write, path::Path};

pub(crate) type Changes = BTreeMap<String, Option<String>>;

#[derive(Debug)]
pub(crate) enum CommitError {
    Unchanged(io::Error),
    Published(io::Error),
}
impl From<io::Error> for CommitError {
    fn from(error: io::Error) -> Self {
        Self::Unchanged(error)
    }
}

pub(crate) fn commit(root: &Path, changes: &Changes) -> std::result::Result<(), CommitError> {
    commit_with(root, changes, exchange, sync_directory)
}

fn sync_directory(path: &Path) -> io::Result<()> {
    fs::File::open(path)?.sync_all()
}

fn exchange(old: &Path, new: &Path) -> io::Result<()> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        rustix::fs::renameat_with(
            rustix::fs::CWD,
            old,
            rustix::fs::CWD,
            new,
            rustix::fs::RenameFlags::EXCHANGE,
        )
        .map_err(Into::into)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (old, new);
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Atomic directory exchange is unavailable on this platform",
        ))
    }
}

fn copy_contents(source: &Path, target: &Path) -> io::Result<()> {
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let metadata = fs::symlink_metadata(entry.path())?;
        let destination = target.join(entry.file_name());
        if metadata.is_dir() {
            fs::create_dir(&destination)?;
            copy_contents(&entry.path(), &destination)?;
            fs::set_permissions(&destination, metadata.permissions())?;
            sync_directory(&destination)?;
        } else if metadata.is_file() {
            fs::copy(entry.path(), &destination)?;
            fs::File::open(&destination)?.sync_all()?;
        } else if metadata.file_type().is_symlink() {
            #[cfg(unix)]
            std::os::unix::fs::symlink(fs::read_link(entry.path())?, &destination)?;
            #[cfg(not(unix))]
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Cannot preserve this symbolic link",
            ));
        } else {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Model directory contains a special file",
            ));
        }
    }
    Ok(())
}

fn commit_with(
    root: &Path,
    changes: &Changes,
    publish: impl FnOnce(&Path, &Path) -> io::Result<()>,
    sync_parent: impl FnOnce(&Path) -> io::Result<()>,
) -> std::result::Result<(), CommitError> {
    let models = root.join("models");
    let metadata = fs::symlink_metadata(&models)?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Atomic changes require an ordinary models directory",
        )
        .into());
    }
    if metadata.permissions().readonly() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Model directory is read-only",
        )
        .into());
    }
    if changes.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Empty change set").into());
    }
    for (name, source) in changes {
        if !super::valid_file(name) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid or protected filename",
            )
            .into());
        }
        if source.is_none() {
            fs::symlink_metadata(models.join(name))?;
        }
    }
    // Stage on the same filesystem. A failed copy or exchange never changes models/.
    let staged = tempfile::Builder::new()
        .prefix(".sysgraf-stage-")
        .tempdir_in(root)?;
    copy_contents(&models, staged.path())?;
    for (name, source) in changes {
        let target = staged.path().join(name);
        let permissions = match fs::symlink_metadata(&target) {
            Ok(metadata) => {
                fs::remove_file(&target)?;
                metadata.is_file().then(|| metadata.permissions())
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound && source.is_some() => None,
            Err(error) => return Err(error.into()),
        };
        if let Some(source) = source {
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&target)?;
            file.write_all(source.as_bytes())?;
            if let Some(permissions) = permissions {
                file.set_permissions(permissions)?;
            }
            file.sync_all()?;
        }
    }
    fs::set_permissions(staged.path(), metadata.permissions())?;
    sync_directory(staged.path())?;
    publish(&models, staged.path())?;
    // From here the complete new model is visible. Report sync errors distinctly.
    sync_parent(root).map_err(CommitError::Published)?;
    // staged now names the previous directory; history was saved before commit.
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::BTreeMap, fs};

    fn fixture() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("models")).unwrap();
        for (name, source) in [
            ("a.k", "old a"),
            ("b.k", "old b"),
            ("keep.k", "# preserved comment\nkeep = 1\n"),
            ("notes.txt", "not KCL"),
        ] {
            fs::write(dir.path().join("models").join(name), source).unwrap();
        }
        dir
    }

    #[test]
    fn commits_a_complete_change_set_preserving_unrelated_source_and_files() {
        let dir = fixture();
        fs::create_dir(dir.path().join("models/notes")).unwrap();
        fs::write(dir.path().join("models/notes/example.json"), "{}").unwrap();
        let changes = BTreeMap::from([
            ("a.k".into(), Some("new a".into())),
            ("b.k".into(), None),
            ("c.k".into(), Some("new c".into())),
        ]);
        commit(dir.path(), &changes).unwrap();
        assert_eq!(
            fs::read_to_string(dir.path().join("models/a.k")).unwrap(),
            "new a"
        );
        assert!(!dir.path().join("models/b.k").exists());
        assert_eq!(
            fs::read_to_string(dir.path().join("models/c.k")).unwrap(),
            "new c"
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("models/keep.k")).unwrap(),
            "# preserved comment\nkeep = 1\n"
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("models/notes.txt")).unwrap(),
            "not KCL"
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("models/notes/example.json")).unwrap(),
            "{}"
        );
        assert!(
            !fs::symlink_metadata(dir.path().join("models"))
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }

    #[test]
    fn rejected_changes_leave_every_original_file_intact() {
        for name in ["../outside.k", "schema.k", "missing.k"] {
            let dir = fixture();
            let changes =
                BTreeMap::from([("a.k".into(), Some("new a".into())), (name.into(), None)]);
            assert!(commit(dir.path(), &changes).is_err());
            assert_eq!(
                fs::read_to_string(dir.path().join("models/a.k")).unwrap(),
                "old a"
            );
            assert_eq!(
                fs::read_to_string(dir.path().join("models/b.k")).unwrap(),
                "old b"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn preserves_symlinks_without_following_them_during_edits() {
        let dir = fixture();
        let external = dir.path().join("outside.k");
        fs::write(&external, "external data").unwrap();
        std::os::unix::fs::symlink(&external, dir.path().join("models/linked.k")).unwrap();
        std::os::unix::fs::symlink("notes.txt", dir.path().join("models/notes-link")).unwrap();
        commit(
            dir.path(),
            &BTreeMap::from([
                ("linked.k".into(), Some("replacement".into())),
                ("a.k".into(), Some("changed".into())),
            ]),
        )
        .unwrap();
        assert_eq!(fs::read_to_string(external).unwrap(), "external data");
        assert_eq!(
            fs::read_to_string(dir.path().join("models/linked.k")).unwrap(),
            "replacement"
        );
        assert_eq!(
            fs::read_link(dir.path().join("models/notes-link"))
                .unwrap()
                .to_str(),
            Some("notes.txt")
        );
    }
    #[test]
    fn distinguishes_rejected_publication_from_a_post_commit_sync_failure() {
        let changes = BTreeMap::from([
            ("a.k".into(), Some("new a".into())),
            ("b.k".into(), Some("new b".into())),
        ]);
        let dir = fixture();
        let error = commit_with(
            dir.path(),
            &changes,
            |_, _| Err(std::io::ErrorKind::PermissionDenied.into()),
            sync_directory,
        )
        .unwrap_err();
        assert!(matches!(error, CommitError::Unchanged(_)));
        assert_eq!(
            fs::read_to_string(dir.path().join("models/a.k")).unwrap(),
            "old a"
        );
        let error = commit_with(dir.path(), &changes, exchange, |_| {
            Err(std::io::ErrorKind::Other.into())
        })
        .unwrap_err();
        assert!(matches!(error, CommitError::Published(_)));
        assert_eq!(
            fs::read_to_string(dir.path().join("models/a.k")).unwrap(),
            "new a"
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("models/b.k")).unwrap(),
            "new b"
        );
    }

    #[cfg(unix)]
    #[test]
    fn refuses_special_files_and_symlink_roots_without_publishing_a_partial_copy() {
        let dir = fixture();
        let _socket =
            std::os::unix::net::UnixListener::bind(dir.path().join("models/socket")).unwrap();
        let changes = BTreeMap::from([
            ("a.k".into(), Some("new a".into())),
            ("b.k".into(), Some("new b".into())),
        ]);
        assert!(commit(dir.path(), &changes).is_err());
        assert_eq!(
            fs::read_to_string(dir.path().join("models/a.k")).unwrap(),
            "old a"
        );
        let other = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(dir.path().join("models"), other.path().join("models")).unwrap();
        assert!(commit(other.path(), &changes).is_err());
        assert!(
            fs::symlink_metadata(other.path().join("models"))
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }

    #[test]
    fn process_exit_before_and_after_publication_never_exposes_a_partial_model() {
        for phase in ["before", "after"] {
            let dir = fixture();
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "transactions::tests::crash_worker",
                    "--nocapture",
                ])
                .env("SYSGRAF_TRANSACTION_TEST_ROOT", dir.path())
                .env("SYSGRAF_TRANSACTION_TEST_PHASE", phase)
                .status()
                .unwrap();
            assert_eq!(status.code(), Some(73));
            let prefix = if phase == "before" { "old" } else { "new" };
            for name in ["a", "b"] {
                assert_eq!(
                    fs::read_to_string(dir.path().join(format!("models/{name}.k"))).unwrap(),
                    format!("{prefix} {name}")
                );
            }
        }
    }

    #[test]
    fn crash_worker() {
        let Some(root) = std::env::var_os("SYSGRAF_TRANSACTION_TEST_ROOT") else {
            return;
        };
        let phase = std::env::var("SYSGRAF_TRANSACTION_TEST_PHASE").unwrap();
        let changes = BTreeMap::from([
            ("a.k".into(), Some("new a".into())),
            ("b.k".into(), Some("new b".into())),
        ]);
        commit_with(
            std::path::Path::new(&root),
            &changes,
            |old, new| {
                if phase == "before" {
                    std::process::exit(73);
                }
                exchange(old, new)
            },
            |_| std::process::exit(73),
        )
        .unwrap();
    }
}
