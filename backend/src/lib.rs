pub mod auth;
pub mod cache;
pub mod config;
pub mod dto;
pub mod email;
pub mod error;
pub mod models;
pub mod routes;
pub mod state;

use std::sync::Arc;

use axum::{
    http::{header, HeaderValue, Method},
    routing::{get, patch, post},
    Router,
};
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};

use crate::{
    cache::InMemoryTaskCache,
    config::Config,
    email::EmailService,
    state::AppState,
};

pub async fn init_db(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let pool = SqlitePoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await?;

    // Enforce foreign key constraints in SQLite.
    sqlx::query("PRAGMA foreign_keys = ON;")
        .execute(&pool)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    Ok(pool)
}

pub fn build_state(pool: SqlitePool, config: Config) -> AppState {
    let cache = Arc::new(InMemoryTaskCache::new(config.cache_ttl_seconds));
    let email = EmailService::new(config.is_dev());

    AppState {
        pool,
        config: Arc::new(config),
        cache,
        email,
    }
}

pub fn build_app(state: AppState) -> Router {
    let cors = if state.config.cors_origin.trim() == "*" {
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::PATCH,
                Method::DELETE,
                Method::OPTIONS,
            ])
            .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
    } else {
        let allowed: Vec<HeaderValue> = state
            .config
            .cors_origin
            .split(',')
            .filter_map(|origin| origin.trim().parse::<HeaderValue>().ok())
            .collect();

        CorsLayer::new()
            .allow_origin(allowed)
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::PATCH,
                Method::DELETE,
                Method::OPTIONS,
            ])
            .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
    };

    Router::new()
        .route("/health", get(routes::health::health_check))
        .route("/seed/users", post(routes::seed::seed_users))
        .route("/auth/login", post(routes::auth::login))
        .route("/auth/verify-2fa", post(routes::auth::verify_2fa))
        .route("/auth/me", get(routes::auth::me))
        .route(
            "/dev/email-logs/latest",
            get(routes::dev::latest_email_log),
        )
        .route("/dev/email-logs", get(routes::dev::list_email_logs))
        .route("/users", get(routes::users::list_users))
        .route(
            "/tasks",
            post(routes::tasks::create_task).get(routes::tasks::list_all_tasks),
        )
        .route("/tasks/assign", post(routes::tasks::assign_tasks))
        .route("/tasks/view-my-tasks", get(routes::tasks::view_my_tasks))
        .route(
            "/tasks/{id}",
            patch(routes::tasks::update_task).delete(routes::tasks::delete_task),
        )
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
