use axum::{extract::State, Json};

use crate::{
    auth::AdminUser,
    dto::UserPublicDto,
    error::AppResult,
    models::User,
    state::AppState,
};

pub async fn list_users(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> AppResult<Json<Vec<UserPublicDto>>> {
    let users = sqlx::query_as::<_, User>(
        r#"
        SELECT id, full_name, email, hashed_password, role, created_at, updated_at
        FROM users
        ORDER BY role ASC, email ASC
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    let dtos = users
        .into_iter()
        .map(|u| UserPublicDto {
            id: u.id,
            full_name: u.full_name,
            email: u.email,
            role: u.role,
            created_at: u.created_at,
            updated_at: u.updated_at,
        })
        .collect();

    Ok(Json(dtos))
}
