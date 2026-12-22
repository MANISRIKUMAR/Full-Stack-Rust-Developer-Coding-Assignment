use std::sync::Arc;

use sqlx::SqlitePool;

use crate::{cache::TaskCache, config::Config, email::EmailService};

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub config: Arc<Config>,
    pub cache: Arc<dyn TaskCache>,
    pub email: EmailService,
}
