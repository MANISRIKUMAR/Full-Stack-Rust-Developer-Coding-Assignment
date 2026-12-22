use axum::{
    extract::{Query, State},
    Json,
};

use crate::{
    dto::DevEmailQuery,
    email::DevEmailEntry,
    error::{AppError, AppResult},
    models::EmailLog,
    state::AppState,
};

pub async fn latest_email_log(
    State(state): State<AppState>,
    Query(query): Query<DevEmailQuery>,
) -> AppResult<Json<DevEmailEntry>> {
    if !state.config.is_dev() {
        return Err(AppError::Forbidden(
            "Development email log endpoint is disabled outside development mode.".to_string(),
        ));
    }

    let filter = query
        .email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let entry = state
        .email
        .latest_dev_email(filter)
        .await
        .ok_or_else(|| AppError::NotFound("No verification email found.".to_string()))?;

    Ok(Json(entry))
}

pub async fn list_email_logs(State(state): State<AppState>) -> AppResult<Json<Vec<EmailLog>>> {
    if !state.config.is_dev() {
        return Err(AppError::Forbidden(
            "Development email log endpoint is disabled outside development mode.".to_string(),
        ));
    }

    let logs = state.email.list_email_logs(&state.pool).await?;
    Ok(Json(logs))
}
