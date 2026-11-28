use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use config::JournalDurability;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub(super) struct ErasureRecord {
    pub intent_id: Uuid,
    pub user_id: Uuid,
    pub deleted_at: i64,
    pub completed: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyRecord {
    user_id: Uuid,
    deleted_at: i64,
    #[serde(default)]
    completed: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Event {
    version: u8,
    event_id: Uuid,
    user_id: Uuid,
    deleted_at: i64,
    completion_of: Option<Uuid>,
}

pub(crate) struct ErasureJournal {
    path: PathBuf,
    durability: JournalDurability,
}

impl ErasureJournal {
    #[cfg(test)]
    pub(crate) fn new(path: PathBuf) -> Self {
        Self {
            path,
            durability: JournalDurability::Filesystem,
        }
    }

    pub(crate) fn open(
        path: PathBuf,
        durability: JournalDurability,
        legacy: Option<&Path>,
    ) -> Result<Self> {
        if let Some(legacy) = legacy {
            match std::fs::symlink_metadata(legacy) {
                Ok(_) => {
                    let mut entries = std::fs::read_dir(legacy)
                        .context("reading legacy account erasure journal")?;
                    ensure!(
                        entries.next().transpose()?.is_none(),
                        "legacy erasure journal {} is not empty; migrate its records to {} or set ACCOUNT_ERASURE_JOURNAL_DIR explicitly",
                        legacy.display(),
                        path.display()
                    );
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error).context("checking legacy account erasure journal"),
            }
        }
        let mut directory = std::fs::DirBuilder::new();
        directory.recursive(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            directory.mode(0o700);
        }
        // A missing mount parent must not become a local fallback.
        if let Err(error) = directory.create(&path)
            && error.kind() != std::io::ErrorKind::AlreadyExists
        {
            return Err(error).with_context(|| {
                format!(
                    "creating erasure journal {}; its storage parent must exist",
                    path.display()
                )
            });
        }
        ensure!(
            path.is_dir(),
            "erasure journal is not a directory: {}",
            path.display()
        );
        let journal = Self { path, durability };
        journal.sync_directory()?;
        if durability == JournalDurability::Filesystem {
            let parent = journal
                .path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            sync_directory(parent)?;
        }
        Ok(journal)
    }

    fn sync_directory(&self) -> Result<()> {
        if self.durability == JournalDurability::Filesystem {
            sync_directory(&self.path)?;
        }
        Ok(())
    }

    fn read_file(&self, path: &Path) -> Result<Vec<u8>> {
        ensure!(
            std::fs::symlink_metadata(path)?.file_type().is_file(),
            "erasure journal entry is not a regular file: {}",
            path.display()
        );
        let bytes = std::fs::read(path)?;
        if self.durability == JournalDurability::Filesystem {
            // A local reader can observe a marker before its writer finishes syncing.
            File::open(path)?.sync_all()?;
        }
        Ok(bytes)
    }

    fn event(&self, id: Uuid) -> Result<Event> {
        ensure!(
            self.read_file(&self.path.join(format!("{id}.commit")))?
                .is_empty(),
            "invalid erasure commit marker"
        );
        let event: Event =
            serde_json::from_slice(&self.read_file(&self.path.join(format!("{id}.event.json")))?)
                .context("invalid committed erasure event")?;
        ensure!(
            event.version == 1
                && event.event_id == id
                && !id.is_nil()
                && !event.user_id.is_nil()
                && event.deleted_at >= 0
                && event.completion_of != Some(id),
            "invalid erasure event identity"
        );
        Ok(event)
    }

    fn legacy_record(&self, id: Uuid) -> Result<ErasureRecord> {
        let record: LegacyRecord =
            serde_json::from_slice(&self.read_file(&self.path.join(format!("{id}.json")))?)
                .context("invalid legacy account erasure record")?;
        ensure!(
            record.user_id == id && !id.is_nil() && record.deleted_at >= 0,
            "invalid legacy erasure record identity"
        );
        Ok(ErasureRecord {
            intent_id: id,
            user_id: id,
            deleted_at: record.deleted_at,
            completed: record.completed,
        })
    }

    pub(super) fn records(&self) -> Result<Vec<ErasureRecord>> {
        let mut intents = BTreeMap::new();
        let mut completions = Vec::new();
        for entry in std::fs::read_dir(&self.path).context("opening account erasure journal")? {
            let name = entry?.file_name();
            let name = name.to_str().context("invalid erasure journal filename")?;
            if name.starts_with(".pending-") {
                continue;
            }
            if let Some(id) = name.strip_suffix(".event.json") {
                parse_id(id)?;
                continue;
            }
            if let Some(id) = name.strip_suffix(".commit") {
                let event = self.event(parse_id(id)?)?;
                if event.completion_of.is_some() {
                    completions.push(event);
                } else {
                    ensure!(
                        intents.insert(event.event_id, event.intent()).is_none(),
                        "duplicate erasure intent identity"
                    );
                }
            } else {
                let id = parse_id(
                    name.strip_suffix(".json")
                        .context("unknown erasure journal entry")?,
                )?;
                ensure!(
                    intents.insert(id, self.legacy_record(id)?).is_none(),
                    "duplicate erasure intent identity"
                );
            }
        }
        for completion in completions {
            let id = completion.completion_of.unwrap();
            if let std::collections::btree_map::Entry::Vacant(entry) = intents.entry(id) {
                // Listings across pages need not be a snapshot; resolve the exact immutable intent.
                let intent = match std::fs::symlink_metadata(self.path.join(format!("{id}.commit")))
                {
                    Ok(_) => {
                        let event = self.event(id)?;
                        ensure!(
                            event.completion_of.is_none(),
                            "completion references another completion"
                        );
                        event.intent()
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                        self.legacy_record(id)?
                    }
                    Err(error) => return Err(error.into()),
                };
                entry.insert(intent);
            }
            let intent = intents.get_mut(&id).unwrap();
            ensure!(
                intent.user_id == completion.user_id && intent.deleted_at == completion.deleted_at,
                "erasure completion does not match its intent"
            );
            intent.completed = true;
        }
        self.sync_directory()?;
        Ok(intents.into_values().collect())
    }

    pub(super) fn contains(&self, id: Uuid) -> Result<bool> {
        Ok(self.records()?.iter().any(|record| record.user_id == id))
    }

    pub(super) fn inventory(&self) -> Result<BTreeMap<String, String>> {
        self.records()?;
        let mut files = BTreeMap::new();
        for entry in std::fs::read_dir(&self.path)? {
            let name = entry?
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("invalid journal filename"))?;
            if name.starts_with(".pending-") {
                continue;
            }
            let names = if let Some(id) = name.strip_suffix(".commit") {
                vec![name.clone(), format!("{id}.event.json")]
            } else if name.ends_with(".json") && !name.ends_with(".event.json") {
                vec![name]
            } else {
                continue;
            };
            for name in names {
                files.insert(
                    name.clone(),
                    format!(
                        "{:x}",
                        Sha256::digest(self.read_file(&self.path.join(&name))?)
                    ),
                );
            }
        }
        Ok(files)
    }

    pub(super) fn record(&self, id: Uuid) -> Result<ErasureRecord> {
        let event = Event {
            version: 1,
            event_id: Uuid::new_v4(),
            user_id: id,
            deleted_at: chrono::Utc::now().timestamp(),
            completion_of: None,
        };
        self.publish(&event)?;
        Ok(event.intent())
    }

    pub(super) fn complete(&self, intent: &ErasureRecord) -> Result<()> {
        if !intent.completed {
            self.publish(&Event {
                version: 1,
                event_id: Uuid::new_v4(),
                user_id: intent.user_id,
                deleted_at: intent.deleted_at,
                completion_of: Some(intent.intent_id),
            })?;
        }
        Ok(())
    }

    fn publish(&self, event: &Event) -> Result<()> {
        self.publish_with(event, File::sync_all)
    }

    fn publish_with(
        &self,
        event: &Event,
        sync: impl Fn(&File) -> std::io::Result<()>,
    ) -> Result<()> {
        let id = event.event_id;
        write_new(
            &self.path.join(format!("{id}.event.json")),
            &serde_json::to_vec(event)?,
            &sync,
        )?;
        // Failed or interrupted payloads remain invisible to recovery without this marker.
        write_new(&self.path.join(format!("{id}.commit")), b"", &sync)?;
        self.sync_directory()
    }
}

impl Event {
    fn intent(&self) -> ErasureRecord {
        ErasureRecord {
            intent_id: self.event_id,
            user_id: self.user_id,
            deleted_at: self.deleted_at,
            completed: false,
        }
    }
}

fn parse_id(text: &str) -> Result<Uuid> {
    let id = Uuid::parse_str(text)?;
    ensure!(
        !id.is_nil() && id.to_string() == text,
        "noncanonical erasure filename"
    );
    Ok(id)
}

fn write_new(
    path: &Path,
    bytes: &[u8],
    sync: &impl Fn(&File) -> std::io::Result<()>,
) -> Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(bytes)?;
    sync(&file)?;
    drop(file);
    Ok(())
}

fn sync_directory(path: &Path) -> Result<()> {
    File::open(path)
        .with_context(|| format!("opening erasure journal directory {}", path.display()))?
        .sync_all()
        .with_context(|| format!("syncing erasure journal directory {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> PathBuf {
        let root = std::env::temp_dir().join(format!("erasure-journal-{}", Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        root
    }

    fn snapshot(path: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        std::fs::read_dir(path)
            .unwrap()
            .map(|entry| {
                let path = entry.unwrap().path();
                let bytes = std::fs::read(&path).unwrap();
                (path, bytes)
            })
            .collect()
    }

    #[test]
    fn backup_inventory_preserves_committed_payloads_and_detects_missing_evidence() {
        let path = root();
        let journal = ErasureJournal::new(path.clone());
        let intent = journal.record(Uuid::new_v4()).unwrap();
        let baseline = journal.inventory().unwrap();
        assert_eq!(baseline.len(), 2);
        journal.complete(&intent).unwrap();
        std::fs::write(path.join(".pending-ignored.json"), b"partial").unwrap();
        let latest = journal.inventory().unwrap();
        assert_eq!(latest.len(), 4);
        assert!(
            baseline
                .iter()
                .all(|(name, hash)| latest.get(name) == Some(hash))
        );
        std::fs::remove_file(path.join(format!("{}.event.json", intent.intent_id))).unwrap();
        assert!(journal.inventory().is_err());
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn completion_never_rewrites_existing_intent_bytes() {
        for durability in [
            JournalDurability::Filesystem,
            JournalDurability::ObjectMount,
        ] {
            let root = root();
            let journal = ErasureJournal::open(root.clone(), durability, None).unwrap();
            let user = Uuid::new_v4();
            let intent = journal.record(user).unwrap();
            let before = snapshot(&root);
            journal.complete(&intent).unwrap();
            journal.complete(&intent).unwrap();
            let retry = journal.record(user).unwrap();
            assert_ne!(intent.intent_id, retry.intent_id);
            for (path, bytes) in before {
                assert_eq!(std::fs::read(path).unwrap(), bytes);
            }
            let records = journal.records().unwrap();
            assert_eq!(records.len(), 2);
            assert!(
                records
                    .iter()
                    .find(|r| r.intent_id == intent.intent_id)
                    .unwrap()
                    .completed
            );
            assert!(
                !records
                    .iter()
                    .find(|r| r.intent_id == retry.intent_id)
                    .unwrap()
                    .completed
            );
            let event = journal.event(intent.intent_id).unwrap();
            let before = snapshot(&root);
            assert!(journal.publish(&event).is_err());
            assert_eq!(snapshot(&root), before);
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn independent_writers_and_readers_share_immutable_events() {
        let root = root();
        std::thread::scope(|scope| {
            for _ in 0..8 {
                let root = &root;
                scope.spawn(move || {
                    let journal = ErasureJournal::new(root.clone());
                    for _ in 0..4 {
                        let intent = journal.record(Uuid::new_v4()).unwrap();
                        journal.complete(&intent).unwrap();
                        journal.records().unwrap();
                    }
                });
            }
        });
        let journal = ErasureJournal::new(root.clone());
        let records = journal.records().unwrap();
        assert_eq!(records.len(), 32);
        assert!(records.iter().all(|r| r.completed));
        assert_eq!(snapshot(&root).len(), 128);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn uncommitted_uploads_are_ignored_but_corrupt_committed_events_fail_closed() {
        let root = root();
        let journal = ErasureJournal::new(root.clone());
        let id = Uuid::new_v4();
        let path = root.join(format!("{id}.event.json"));
        std::fs::write(&path, b"{\"version\":").unwrap();
        assert!(journal.records().unwrap().is_empty());
        let intent = journal.record(Uuid::new_v4()).unwrap();
        assert!(journal.contains(intent.user_id).unwrap());
        write_new(&root.join(format!("{id}.commit")), b"", &File::sync_all).unwrap();
        assert!(journal.records().is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn completion_cannot_acknowledge_another_account_or_a_missing_intent() {
        for missing in [false, true] {
            let root = root();
            let journal = ErasureJournal::new(root.clone());
            let intent = journal.record(Uuid::new_v4()).unwrap();
            journal
                .publish(&Event {
                    version: 1,
                    event_id: Uuid::new_v4(),
                    user_id: if missing {
                        intent.user_id
                    } else {
                        Uuid::new_v4()
                    },
                    deleted_at: intent.deleted_at,
                    completion_of: Some(if missing {
                        Uuid::new_v4()
                    } else {
                        intent.intent_id
                    }),
                })
                .unwrap();
            assert!(journal.records().is_err());
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn legacy_records_remain_readable_and_are_never_rewritten() {
        let root = root();
        let journal = ErasureJournal::new(root.clone());
        let user = Uuid::new_v4();
        let path = root.join(format!("{user}.json"));
        let bytes = serde_json::to_vec(&serde_json::json!({
            "user_id":user, "deleted_at":123,
        }))
        .unwrap();
        std::fs::write(&path, &bytes).unwrap();
        std::fs::write(root.join(".pending-old-upload"), b"broken").unwrap();
        let record = journal.records().unwrap().pop().unwrap();
        assert!(!record.completed);
        journal.complete(&record).unwrap();
        assert!(journal.records().unwrap()[0].completed);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        let before = snapshot(&root);
        journal.complete(&journal.records().unwrap()[0]).unwrap();
        assert_eq!(snapshot(&root), before);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn marker_failure_never_overwrites_an_existing_file() {
        let root = root();
        let journal = ErasureJournal::new(root.clone());
        let event = Event {
            version: 1,
            event_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            deleted_at: 123,
            completion_of: None,
        };
        let marker = root.join(format!("{}.commit", event.event_id));
        std::fs::write(&marker, b"existing data").unwrap();
        assert!(journal.publish(&event).is_err());
        assert_eq!(std::fs::read(marker).unwrap(), b"existing data");
        assert!(journal.records().is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn publication_requires_payload_then_marker_sync_and_propagates_both_failures() {
        for fail_at in [None, Some(1), Some(2)] {
            let root = root();
            let journal = ErasureJournal::new(root.clone());
            journal.record(Uuid::new_v4()).unwrap();
            let original = snapshot(&root);
            let event = Event {
                version: 1,
                event_id: Uuid::new_v4(),
                user_id: Uuid::new_v4(),
                deleted_at: 123,
                completion_of: None,
            };
            let lengths = std::cell::RefCell::new(Vec::new());
            let result = journal.publish_with(&event, |file| {
                let mut lengths = lengths.borrow_mut();
                lengths.push(file.metadata()?.len());
                if fail_at == Some(lengths.len()) {
                    return Err(std::io::Error::other("injected synchronization failure"));
                }
                file.sync_all()
            });
            assert_eq!(result.is_err(), fail_at.is_some());
            assert_eq!(lengths.borrow().len(), fail_at.unwrap_or(2));
            assert!(lengths.borrow()[0] > 0);
            if fail_at != Some(1) {
                assert_eq!(lengths.borrow()[1], 0);
            }
            assert_eq!(
                root.join(format!("{}.commit", event.event_id)).exists(),
                fail_at != Some(1)
            );
            if let Err(error) = result {
                assert!(error.to_string().contains("injected synchronization"));
            }
            for (path, bytes) in original {
                assert_eq!(std::fs::read(path).unwrap(), bytes);
            }
            let retry = journal.record(event.user_id).unwrap();
            journal.complete(&retry).unwrap();
            assert!(journal.contains(event.user_id).unwrap());
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn startup_initialization_is_private_idempotent_and_preserves_records() {
        let root = root();
        let path = root.join("account-erasures");
        std::thread::scope(|scope| {
            for _ in 0..4 {
                let path = &path;
                scope.spawn(move || {
                    ErasureJournal::open(path.clone(), JournalDurability::Filesystem, None).unwrap()
                });
            }
        });
        let journal = ErasureJournal::new(path.clone());
        let intent = journal.record(Uuid::new_v4()).unwrap();
        journal.complete(&intent).unwrap();
        let original = snapshot(&path);
        let reopened =
            ErasureJournal::open(path.clone(), JournalDurability::Filesystem, None).unwrap();
        assert!(reopened.records().unwrap()[0].completed);
        assert_eq!(snapshot(&path), original);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o700
            );
            for path in original.keys() {
                assert_eq!(
                    std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
                    0o600
                );
            }
        }
        std::fs::remove_dir_all(&path).unwrap();
        assert!(journal.records().is_err());
        assert!(journal.record(Uuid::new_v4()).is_err());
        assert!(!path.exists());
        std::fs::remove_dir(root).unwrap();
    }

    #[test]
    fn startup_preserves_missing_parents_obstructions_and_legacy_history() {
        let root = root();
        let path = root.join("missing-mount/journal");
        assert!(ErasureJournal::open(path.clone(), JournalDurability::Filesystem, None).is_err());
        assert!(!path.parent().unwrap().exists());
        let path = root.join("journal");
        std::fs::write(&path, b"existing file").unwrap();
        assert!(ErasureJournal::open(path.clone(), JournalDurability::Filesystem, None).is_err());
        assert_eq!(std::fs::read(path).unwrap(), b"existing file");
        let legacy = root.join(".account-erasures");
        let target = root.join("account-erasures");
        let old =
            ErasureJournal::open(legacy.clone(), JournalDurability::Filesystem, None).unwrap();
        let intent = old.record(Uuid::new_v4()).unwrap();
        assert!(
            ErasureJournal::open(target.clone(), JournalDurability::Filesystem, Some(&legacy))
                .is_err()
        );
        assert!(!target.exists());
        std::fs::rename(&legacy, &target).unwrap();
        assert!(
            ErasureJournal::open(target, JournalDurability::Filesystem, Some(&legacy))
                .unwrap()
                .contains(intent.user_id)
                .unwrap()
        );
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("unavailable"), &legacy).unwrap();
            assert!(
                ErasureJournal::open(
                    root.join("other"),
                    JournalDurability::Filesystem,
                    Some(&legacy)
                )
                .is_err()
            );
        }
        std::fs::remove_dir_all(root).unwrap();
    }
}
