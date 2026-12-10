//! Bounded reuse of validated, deterministic KCL compilation results.
use crate::Result;
use serde_json::Value;
use std::{collections::VecDeque, future::Future, path::PathBuf, sync::Arc};
use tokio::sync::{Mutex, OnceCell};

const MAX_ENTRIES: usize = 4;
const MAX_ENTRY_BYTES: usize = 8 * 1024 * 1024;
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Key {
    pub root: PathBuf,
    pub worker: PathBuf,
    pub revision: String,
}
struct Compiled {
    model: Value,
    reusable: bool,
}
struct Entry {
    key: Key,
    cell: Arc<OnceCell<Compiled>>,
}
#[derive(Clone, Default)]
pub(crate) struct Cache {
    entries: Arc<Mutex<VecDeque<Entry>>>,
}
impl Cache {
    async fn remove(&self, key: &Key, cell: &Arc<OnceCell<Compiled>>) {
        let mut entries = self.entries.lock().await;
        if let Some(index) = entries
            .iter()
            .position(|entry| entry.key == *key && Arc::ptr_eq(&entry.cell, cell))
        {
            entries.remove(index);
        }
    }
    pub async fn get<F, Fut>(&self, key: Key, compile: F) -> Result<Value>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<Value>>,
    {
        let cell = {
            let mut entries = self.entries.lock().await;
            if let Some(index) = entries.iter().position(|entry| entry.key == key) {
                let entry = entries.remove(index).unwrap();
                let cell = entry.cell.clone();
                entries.push_back(entry);
                cell
            } else {
                if entries.len() == MAX_ENTRIES {
                    entries.pop_front();
                }
                let cell = Arc::new(OnceCell::new());
                entries.push_back(Entry {
                    key: key.clone(),
                    cell: cell.clone(),
                });
                cell
            }
        };
        // The global LRU lock is released before awaiting an isolated worker.
        // OnceCell retries after failed or cancelled initialization.
        let result = cell
            .get_or_try_init(|| async {
                let model = compile().await?;
                let reusable = model.to_string().len() <= MAX_ENTRY_BYTES;
                Ok::<_, crate::ApiError>(Compiled { model, reusable })
            })
            .await;
        match result {
            Ok(compiled) => {
                if !compiled.reusable {
                    self.remove(&key, &cell).await;
                }
                Ok(compiled.model.clone())
            }
            Err(error) => {
                self.remove(&key, &cell).await;
                Err(error)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    fn key(revision: &str) -> Key {
        Key {
            root: "project-a".into(),
            worker: "worker".into(),
            revision: revision.into(),
        }
    }
    async fn read(cache: &Cache, key: Key, count: &AtomicUsize) -> Value {
        cache
            .get(key, || async {
                let n = count.fetch_add(1, Ordering::SeqCst);
                tokio::task::yield_now().await;
                Ok(json!({"generation":n}))
            })
            .await
            .unwrap()
    }
    #[tokio::test]
    async fn unchanged_concurrent_reads_share_compilation_and_return_independent_values() {
        let cache = Cache::default();
        let count = AtomicUsize::new(0);
        let (mut a, b) = tokio::join!(
            read(&cache, key("same"), &count),
            read(&cache, key("same"), &count)
        );
        assert_eq!(count.load(Ordering::SeqCst), 1);
        assert_eq!(a, b);
        a["generation"] = json!(99);
        assert_eq!(read(&cache, key("same"), &count).await, b);
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }
    #[tokio::test]
    async fn project_worker_and_source_revision_are_independent_cache_keys() {
        let cache = Cache::default();
        let count = AtomicUsize::new(0);
        let original = key("a");
        let mut project = original.clone();
        project.root = "project-b".into();
        let mut worker = original.clone();
        worker.worker = "other-worker".into();
        for k in [original.clone(), project, worker, key("b")] {
            read(&cache, k, &count).await;
        }
        assert_eq!(count.load(Ordering::SeqCst), 4);
        read(&cache, original, &count).await;
        assert_eq!(count.load(Ordering::SeqCst), 4);
    }
    #[tokio::test]
    async fn least_recently_used_entries_are_evicted_at_the_bound() {
        let cache = Cache::default();
        let count = AtomicUsize::new(0);
        for i in 0..MAX_ENTRIES {
            read(&cache, key(&i.to_string()), &count).await;
        }
        read(&cache, key("0"), &count).await;
        read(&cache, key("new"), &count).await;
        read(&cache, key("0"), &count).await;
        assert_eq!(count.load(Ordering::SeqCst), MAX_ENTRIES + 1);
        read(&cache, key("1"), &count).await;
        assert_eq!(count.load(Ordering::SeqCst), MAX_ENTRIES + 2);
    }
    #[tokio::test]
    async fn failed_compilations_and_oversized_models_are_not_retained() {
        let cache = Cache::default();
        let count = AtomicUsize::new(0);
        assert!(
            cache
                .get(key("error"), || async {
                    Err(crate::fail("invalid_kcl", "test"))
                })
                .await
                .is_err()
        );
        read(&cache, key("error"), &count).await;
        read(&cache, key("error"), &count).await;
        assert_eq!(count.load(Ordering::SeqCst), 1);
        for _ in 0..2 {
            let value = cache
                .get(key("large"), || async {
                    count.fetch_add(1, Ordering::SeqCst);
                    Ok(json!("x".repeat(MAX_ENTRY_BYTES + 1)))
                })
                .await
                .unwrap();
            assert_eq!(value.as_str().unwrap().len(), MAX_ENTRY_BYTES + 1);
        }
        assert_eq!(count.load(Ordering::SeqCst), 3);
    }
    #[tokio::test]
    async fn an_evicted_failed_worker_cannot_remove_a_new_successful_entry() {
        let cache = Arc::new(Cache::default());
        let old_cache = cache.clone();
        let (started, ready) = tokio::sync::oneshot::channel();
        let (finish, finished) = tokio::sync::oneshot::channel();
        let old = tokio::spawn(async move {
            old_cache
                .get(key("same"), || async {
                    started.send(()).unwrap();
                    finished.await.unwrap();
                    Err(crate::fail("invalid_kcl", "old worker failed"))
                })
                .await
        });
        ready.await.unwrap();
        let count = AtomicUsize::new(0);
        for i in 0..MAX_ENTRIES {
            read(&cache, key(&i.to_string()), &count).await;
        }
        let replacement = read(&cache, key("same"), &count).await;
        finish.send(()).unwrap();
        assert!(old.await.unwrap().is_err());
        assert_eq!(read(&cache, key("same"), &count).await, replacement);
        assert_eq!(count.load(Ordering::SeqCst), MAX_ENTRIES + 1);
    }
    #[tokio::test]
    async fn a_cancelled_initializer_does_not_poison_future_reads() {
        let cache = Arc::new(Cache::default());
        let clone = cache.clone();
        let (started, ready) = tokio::sync::oneshot::channel();
        let task = tokio::spawn(async move {
            clone
                .get(key("cancel"), || async {
                    let _ = started.send(());
                    std::future::pending::<Result<Value>>().await
                })
                .await
        });
        ready.await.unwrap();
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
        let value = tokio::time::timeout(
            std::time::Duration::from_secs(1),
            cache.get(key("cancel"), || async { Ok(json!({"recovered":true})) }),
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(value["recovered"], true);
    }
}
