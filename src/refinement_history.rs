//! Project-owned refinement transcripts; source context is rebuilt for each turn.

use crate::scope::Request;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Running,
    Ready,
    Answered,
    Failed,
    Interrupted,
    Applied,
    Discarded,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Turn {
    pub id: String,
    pub revision: String,
    pub request: String,
    pub locale: String,
    pub scope: Request,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine: Option<crate::providers::Engine>,
    pub status: Status,
    pub summary: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Conversation {
    pub id: String,
    pub project: String,
    pub created_at: u64,
    pub updated_at: u64,
    pub turns: Vec<Turn>,
}
fn valid_id(id: &str) -> bool {
    Uuid::parse_str(id).is_ok_and(|uuid| uuid.to_string() == id)
}
fn valid_project(id: &str) -> bool {
    id == "demo" || valid_id(id)
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn valid_turn(turn: &Turn) -> bool {
    valid_id(&turn.id)
        && turn.revision.len() == 64
        && turn.revision.bytes().all(|byte| byte.is_ascii_hexdigit())
        && !turn.request.trim().is_empty()
        && turn.request.len() <= 16_000
        && ["en", "ja", "en-ja", "ja-en"].contains(&turn.locale.as_str())
        && ["project", "context", "intent", "node", "module"].contains(&turn.scope.kind.as_str())
        && (if turn.scope.kind == "project" {
            turn.scope.id.is_empty()
        } else {
            !turn.scope.id.trim().is_empty() && turn.scope.id.len() <= 120
        })
        && (turn.scope.kind != "module" || crate::valid_file(&turn.scope.id))
        && turn.summary.len() <= 64_000
        && (matches!(turn.status, Status::Running | Status::Interrupted)
            || !turn.summary.trim().is_empty())
}
impl Conversation {
    pub fn new(project: &str, id: &str) -> Result<Self, String> {
        if !valid_project(project) || !valid_id(id) {
            return Err("conversation_id".into());
        }
        let time = now();
        Ok(Self {
            id: id.into(),
            project: project.into(),
            created_at: time,
            updated_at: time,
            turns: Vec::new(),
        })
    }
    pub fn validate(&self) -> Result<(), String> {
        if !valid_project(&self.project) || !valid_id(&self.id) {
            return Err("conversation_id".into());
        }
        let mut ids = BTreeSet::new();
        for (index, turn) in self.turns.iter().enumerate() {
            if !valid_turn(turn)
                || !ids.insert(&turn.id)
                || (index + 1 < self.turns.len()
                    && matches!(turn.status, Status::Running | Status::Ready))
            {
                return Err("conversation_record".into());
            }
        }
        Ok(())
    }
    pub fn append(
        &mut self,
        id: &str,
        revision: &str,
        request: &str,
        locale: &str,
        scope: Request,
    ) -> Result<(), String> {
        self.validate()?;
        let turn = Turn {
            id: id.into(),
            revision: revision.into(),
            request: request.into(),
            locale: locale.into(),
            scope,
            engine: None,
            status: Status::Running,
            summary: String::new(),
        };
        if !valid_turn(&turn) {
            return Err("conversation_input".into());
        }
        if self
            .turns
            .iter()
            .any(|turn| turn.id == id || matches!(turn.status, Status::Running | Status::Ready))
        {
            return Err("conversation_pending".into());
        }
        self.turns.push(turn);
        self.updated_at = now();
        Ok(())
    }
    pub fn finish(&mut self, id: &str, status: Status, summary: &str) -> Result<(), String> {
        self.validate()?;
        if !matches!(status, Status::Ready | Status::Answered | Status::Failed)
            || summary.trim().is_empty()
            || summary.len() > 64_000
        {
            return Err("conversation_transition".into());
        }
        let turn = self
            .turns
            .iter_mut()
            .find(|turn| turn.id == id)
            .ok_or("conversation_turn")?;
        if turn.status != Status::Running {
            return Err("conversation_transition".into());
        }
        turn.status = status;
        turn.summary = summary.into();
        self.updated_at = now();
        Ok(())
    }
    pub fn resolve(&mut self, id: &str, status: Status) -> Result<(), String> {
        self.validate()?;
        if !matches!(status, Status::Applied | Status::Discarded) {
            return Err("conversation_transition".into());
        }
        let turn = self
            .turns
            .iter_mut()
            .find(|turn| turn.id == id)
            .ok_or("conversation_turn")?;
        if turn.status == status {
            return Ok(());
        }
        if turn.status != Status::Ready {
            return Err("conversation_transition".into());
        }
        turn.status = status;
        self.updated_at = now();
        Ok(())
    }
    /// Call only when no live generator owns this conversation; recovery never replays a request.
    pub fn interrupt_running(&mut self) -> bool {
        let mut changed = false;
        for turn in &mut self.turns {
            if turn.status == Status::Running {
                turn.status = Status::Interrupted;
                changed = true;
            }
        }
        if changed {
            self.updated_at = now();
        }
        changed
    }
    /// Include discussion and acceptance status, never old source snapshots as current source.
    /// The caller supplies fresh scoped KCL separately and checks the complete prompt budget.
    pub fn context(&self, project: &str, max_bytes: usize) -> Result<String, String> {
        self.validate()?;
        if project != self.project {
            return Err("conversation_project".into());
        }
        let context = serde_json::to_string(
            &serde_json::json!({"conversation":self.id,"project":self.project,"turns":self.turns}),
        )
        .map_err(|e| e.to_string())?;
        if context.len() > max_bytes {
            return Err("context_limit".into());
        }
        Ok(context)
    }
}
/// Atomic storage. Callers serialize read/modify/write under the project's refinement action lock.
/// Disk errors and malformed records are surfaced rather than silently replacing history.
pub struct Store {
    root: PathBuf,
    project: String,
}
impl Store {
    pub fn new(root: &Path, project: &str) -> Result<Self, String> {
        if !valid_project(project) {
            return Err("conversation_project".into());
        }
        Ok(Self {
            root: root.join(".sysgraf/refinements"),
            project: project.into(),
        })
    }
    fn path(&self, id: &str) -> Result<PathBuf, String> {
        if !valid_id(id) {
            return Err("conversation_id".into());
        }
        Ok(self.root.join(format!("{id}.json")))
    }
    pub fn save(&self, conversation: &Conversation) -> Result<(), String> {
        conversation.validate()?;
        if conversation.project != self.project {
            return Err("conversation_project".into());
        }
        let path = self.path(&conversation.id)?;
        if path.exists() {
            let previous = self.read(&conversation.id)?;
            if previous.created_at != conversation.created_at
                || previous.turns.len() > conversation.turns.len()
            {
                return Err("conversation_conflict".into());
            }
            for (old, new) in previous.turns.iter().zip(&conversation.turns) {
                let same_input = old.id == new.id
                    && old.revision == new.revision
                    && old.request == new.request
                    && old.locale == new.locale
                    && old.scope.kind == new.scope.kind
                    && old.scope.id == new.scope.id
                    && old.engine == new.engine;
                let valid_transition = if old.status == new.status {
                    old.summary == new.summary
                } else {
                    match (old.status, new.status) {
                        (Status::Running, Status::Ready | Status::Answered | Status::Failed) => {
                            true
                        }
                        (Status::Running, Status::Interrupted)
                        | (Status::Ready, Status::Applied | Status::Discarded) => {
                            old.summary == new.summary
                        }
                        _ => false,
                    }
                };
                if !same_input || !valid_transition {
                    return Err("conversation_conflict".into());
                }
            }
        }

        std::fs::create_dir_all(&self.root).map_err(|e| e.to_string())?;
        let mut temp = tempfile::NamedTempFile::new_in(&self.root).map_err(|e| e.to_string())?;
        let bytes = serde_json::to_vec(conversation).map_err(|e| e.to_string())?;
        temp.write_all(&bytes).map_err(|e| e.to_string())?;
        temp.as_file().sync_all().map_err(|e| e.to_string())?;
        temp.persist(path).map_err(|e| e.to_string())?;
        std::fs::File::open(&self.root)
            .and_then(|file| file.sync_all())
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn read(&self, id: &str) -> Result<Conversation, String> {
        let bytes = std::fs::read(self.path(id)?).map_err(|e| e.to_string())?;
        let record: Conversation = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        record.validate()?;
        if record.project != self.project || record.id != id {
            return Err("conversation_project".into());
        }
        Ok(record)
    }
    pub fn list(&self) -> Result<Vec<Conversation>, String> {
        let entries = match std::fs::read_dir(&self.root) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e.to_string()),
        };
        let mut records = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "json") {
                let id = path
                    .file_stem()
                    .and_then(|id| id.to_str())
                    .ok_or("conversation_id")?;
                records.push(self.read(id)?);
            }
        }
        records.sort_by(|a, b| b.updated_at.cmp(&a.updated_at).then(a.id.cmp(&b.id)));
        Ok(records)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const PROJECT: &str = "00000000-0000-4000-8000-000000000001";
    const THREAD: &str = "00000000-0000-4000-8000-000000000002";
    const JOB: &str = "00000000-0000-4000-8000-000000000003";
    const NEXT: &str = "00000000-0000-4000-8000-000000000004";
    fn conversation() -> Conversation {
        Conversation::new(PROJECT, THREAD).unwrap()
    }
    fn append(c: &mut Conversation, id: &str) -> Result<(), String> {
        c.append(
            id,
            &"a".repeat(64),
            "Keep the existing sign-in policy",
            "en-ja",
            crate::scope::Request {
                kind: "context".into(),
                id: "identity".into(),
            },
        )
    }
    #[test]
    fn follow_ups_preserve_requests_outcomes_and_scopes_without_claiming_unapplied_changes() {
        let mut c = conversation();
        append(&mut c, JOB).unwrap();
        assert!(append(&mut c, NEXT).is_err());
        c.finish(JOB, Status::Ready, "Proposed a passkey option")
            .unwrap();
        assert!(append(&mut c, NEXT).is_err());
        c.resolve(JOB, Status::Discarded).unwrap();
        append(&mut c, NEXT).unwrap();
        c.finish(NEXT, Status::Answered, "No model changes are needed")
            .unwrap();
        let history = c.context(PROJECT, 100_000).unwrap();
        assert!(history.contains("Keep the existing sign-in policy"));
        assert!(history.contains("discarded"));
        assert!(history.contains("answered"));
        assert!(history.contains("identity"));
        assert!(!history.contains("applied"));
        assert!(c.context("demo", 100_000).is_err());
        assert!(c.context(PROJECT, 10).is_err());
    }
    #[test]
    fn durable_transcripts_survive_reload_and_recover_interrupted_turns_without_replay() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path(), PROJECT).unwrap();
        let mut c = conversation();
        append(&mut c, JOB).unwrap();
        store.save(&c).unwrap();
        let mut restored = store.read(THREAD).unwrap();
        assert_eq!(restored.turns[0].status, Status::Running);
        assert!(restored.interrupt_running());
        assert!(!restored.interrupt_running());
        store.save(&restored).unwrap();
        assert_eq!(
            store.read(THREAD).unwrap().turns[0].status,
            Status::Interrupted
        );
        assert!(store.read("../outside").is_err());
        let other = Store::new(dir.path(), "demo").unwrap();
        assert!(other.read(THREAD).is_err());
        assert_eq!(store.list().unwrap().len(), 1);
    }
    #[test]
    fn invalid_inputs_and_status_transitions_leave_the_transcript_unchanged() {
        let mut c = conversation();
        let original = serde_json::to_string(&c).unwrap();
        assert!(
            c.append(
                JOB,
                "bad",
                "",
                "xx",
                crate::scope::Request {
                    kind: "bad".into(),
                    id: "".into()
                }
            )
            .is_err()
        );
        assert_eq!(serde_json::to_string(&c).unwrap(), original);
        append(&mut c, JOB).unwrap();
        assert!(c.resolve(JOB, Status::Applied).is_err());
        assert!(c.finish(JOB, Status::Applied, "Pretend accepted").is_err());
        c.finish(JOB, Status::Ready, "A proposal").unwrap();
        c.resolve(JOB, Status::Applied).unwrap();
        assert!(c.resolve(JOB, Status::Discarded).is_err());
        assert!(append(&mut c, JOB).is_err());
        append(&mut c, NEXT).unwrap();
    }
    #[test]
    fn saving_cannot_rewrite_prior_requests_or_roll_back_completed_turns() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path(), PROJECT).unwrap();
        let mut c = conversation();
        append(&mut c, JOB).unwrap();
        store.save(&c).unwrap();
        let stale = c.clone();
        c.finish(JOB, Status::Ready, "Proposed a change").unwrap();
        store.save(&c).unwrap();
        assert!(store.save(&stale).is_err());
        let mut edited = c.clone();
        edited.turns[0].request = "Rewritten old request".into();
        assert!(store.save(&edited).is_err());
        c.resolve(JOB, Status::Applied).unwrap();
        store.save(&c).unwrap();
        append(&mut c, NEXT).unwrap();
        store.save(&c).unwrap();
        assert!(store.save(&stale).is_err());
        assert_eq!(store.read(THREAD).unwrap().turns.len(), 2);
    }
    #[test]
    fn storage_rejects_corrupt_or_cross_project_records_without_replacing_them() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path(), PROJECT).unwrap();
        let mut c = conversation();
        append(&mut c, JOB).unwrap();
        store.save(&c).unwrap();
        let file = dir
            .path()
            .join(".sysgraf/refinements")
            .join(format!("{THREAD}.json"));
        std::fs::write(&file, b"not json").unwrap();
        assert!(store.read(THREAD).is_err());
        assert!(store.list().is_err());
        assert!(store.save(&c).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), b"not json");
        assert!(
            store
                .save(&Conversation::new("demo", THREAD).unwrap())
                .is_err()
        );
    }
}
