use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use async_trait::async_trait;
use tokio::sync::RwLock;

use crate::dto::ViewMyTasksPayload;

/// Cache abstraction for per-user task responses.
/// Currently implemented with an in-memory store for zero-dependency local dev.
/// Can be swapped with a Redis implementation by implementing this trait.
#[async_trait]
pub trait TaskCache: Send + Sync {
    async fn get_user_tasks(&self, user_id: &str) -> Option<ViewMyTasksPayload>;
    async fn set_user_tasks(&self, user_id: &str, payload: ViewMyTasksPayload);
    async fn invalidate_user(&self, user_id: &str);
    async fn invalidate_users(&self, user_ids: &[String]);
}

#[derive(Clone)]
struct CacheEntry {
    payload: ViewMyTasksPayload,
    expires_at: Instant,
}

#[derive(Clone)]
pub struct InMemoryTaskCache {
    ttl: Duration,
    entries: Arc<RwLock<HashMap<String, CacheEntry>>>,
}

impl InMemoryTaskCache {
    pub fn new(ttl_seconds: u64) -> Self {
        Self {
            ttl: Duration::from_secs(ttl_seconds.max(1)),
            entries: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

#[async_trait]
impl TaskCache for InMemoryTaskCache {
    async fn get_user_tasks(&self, user_id: &str) -> Option<ViewMyTasksPayload> {
        let now = Instant::now();
        {
            let guard = self.entries.read().await;
            let entry = guard.get(user_id)?;
            if entry.expires_at > now {
                return Some(entry.payload.clone());
            }
        }

        // Remove expired entry lazily.
        let mut guard = self.entries.write().await;
        if let Some(entry) = guard.get(user_id) {
            if entry.expires_at <= now {
                guard.remove(user_id);
            }
        }
        None
    }

    async fn set_user_tasks(&self, user_id: &str, payload: ViewMyTasksPayload) {
        let entry = CacheEntry {
            payload,
            expires_at: Instant::now() + self.ttl,
        };
        let mut guard = self.entries.write().await;
        guard.insert(user_id.to_string(), entry);
    }

    async fn invalidate_user(&self, user_id: &str) {
        let mut guard = self.entries.write().await;
        if guard.remove(user_id).is_some() {
            tracing::debug!(user_id = %user_id, "invalidated cached tasks for user");
        }
    }

    async fn invalidate_users(&self, user_ids: &[String]) {
        if user_ids.is_empty() {
            return;
        }
        let mut guard = self.entries.write().await;
        for user_id in user_ids {
            if guard.remove(user_id).is_some() {
                tracing::debug!(user_id = %user_id, "invalidated cached tasks for user");
            }
        }
    }
}
