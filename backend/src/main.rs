use std::net::SocketAddr;

use task_manager_api::{
    build_app, build_state, config::Config, init_db, routes::seed::seed_default_users,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,task_manager_api=debug,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env();
    let pool = init_db(&config.database_url)
        .await
        .expect("Failed to initialize database and run migrations");

    if config.is_dev() {
        seed_default_users(&pool, &config)
            .await
            .expect("Failed to auto-seed default development users");
    }

    let addr: SocketAddr = format!("{}:{}", config.host, config.port)
        .parse()
        .expect("Invalid HOST:PORT configuration");

    let is_dev = config.is_dev();
    let state = build_state(pool, config);
    let app = build_app(state);

    tracing::info!(%addr, dev_mode = is_dev, "Task Manager API listening");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");

    axum::serve(listener, app)
        .await
        .expect("Server exited with error");
}
