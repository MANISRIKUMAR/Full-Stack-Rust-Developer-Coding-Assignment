use axum::{extract::State, http::StatusCode, Json};
use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::{
    auth::hash_password,
    config::Config,
    dto::{SeedUsersResponse, UserPublicDto},
    error::AppResult,
    models::{Role, User},
    state::AppState,
};

async fn ensure_user(
    pool: &SqlitePool,
    full_name: &str,
    email: &str,
    password: &str,
    role: Role,
) -> AppResult<UserPublicDto> {
    let normalized_email = email.trim().to_ascii_lowercase();

    if let Some(existing) = sqlx::query_as::<_, User>(
        r#"
        SELECT id, full_name, email, hashed_password, role, created_at, updated_at
        FROM users
        WHERE email = ?
        "#,
    )
    .bind(&normalized_email)
    .fetch_optional(pool)
    .await?
    {
        return Ok(UserPublicDto {
            id: existing.id,
            full_name: existing.full_name,
            email: existing.email,
            role: existing.role,
            created_at: existing.created_at,
            updated_at: existing.updated_at,
        });
    }

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let hashed_password = hash_password(password)?;
    let role_str = role.as_str().to_string();

    sqlx::query(
        r#"
        INSERT INTO users (id, full_name, email, hashed_password, role, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(full_name)
    .bind(&normalized_email)
    .bind(&hashed_password)
    .bind(&role_str)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;

    Ok(UserPublicDto {
        id,
        full_name: full_name.to_string(),
        email: normalized_email,
        role: role_str,
        created_at: now.clone(),
        updated_at: now,
    })
}

pub async fn seed_default_users(
    pool: &SqlitePool,
    config: &Config,
) -> AppResult<Vec<UserPublicDto>> {
    let admin = ensure_user(
        pool,
        &config.seed_admin_name,
        &config.seed_admin_email,
        &config.seed_admin_password,
        Role::Admin,
    )
    .await?;

    let staff = ensure_user(
        pool,
        &config.seed_staff_name,
        &config.seed_staff_email,
        &config.seed_staff_password,
        Role::Staff,
    )
    .await?;

    Ok(vec![admin, staff])
}

pub async fn seed_users(
    State(state): State<AppState>,
) -> AppResult<(StatusCode, Json<SeedUsersResponse>)> {
    let users = seed_default_users(&state.pool, &state.config).await?;

    Ok((
        StatusCode::OK,
        Json(SeedUsersResponse {
            message: "Admin and James Bond users are ready.".to_string(),
            users,
        }),
    ))
}
