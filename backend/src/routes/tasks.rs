use std::collections::HashSet;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use uuid::Uuid;

use crate::{
    auth::{AdminUser, AuthUser},
    dto::{
        AssignTasksRequest, AssignTasksResponse, CacheMetadataDto, CreateTaskRequest,
        MyTaskItemDto, MyTasksSummaryDto, MyTasksUserDto, TaskResponseDto, UpdateTaskRequest,
        ViewMyTasksPayload, ViewMyTasksResponse,
    },
    error::{AppError, AppResult},
    models::{Task, TaskWithAssignee, User},
    state::AppState,
};

fn to_task_response(row: TaskWithAssignee) -> TaskResponseDto {
    TaskResponseDto {
        id: row.id,
        title: row.title,
        description: row.description,
        status: row.status,
        priority: row.priority,
        created_by_id: row.created_by_id,
        assigned_to_id: row.assigned_to_id,
        assigned_to_email: row.assigned_to_email,
        assigned_to_name: row.assigned_to_name,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

async fn resolve_user(
    state: &AppState,
    user_id: Option<&str>,
    email: Option<&str>,
) -> AppResult<User> {
    if let Some(id) = user_id.map(str::trim).filter(|s| !s.is_empty()) {
        return sqlx::query_as::<_, User>(
            "SELECT id, full_name, email, hashed_password, role, created_at, updated_at FROM users WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User with id '{id}' not found.")));
    }

    if let Some(email) = email.map(str::trim).filter(|s| !s.is_empty()) {
        let normalized = email.to_ascii_lowercase();
        return sqlx::query_as::<_, User>(
            "SELECT id, full_name, email, hashed_password, role, created_at, updated_at FROM users WHERE email = ?",
        )
        .bind(&normalized)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User with email '{normalized}' not found.")));
    }

    Err(AppError::BadRequest(
        "Either assigned_to_id or assigned_to_email must be provided.".to_string(),
    ))
}

async fn fetch_task_with_assignee(state: &AppState, task_id: &str) -> AppResult<TaskWithAssignee> {
    sqlx::query_as::<_, TaskWithAssignee>(
        r#"
        SELECT
            t.id,
            t.title,
            t.description,
            t.status,
            t.priority,
            t.created_by_id,
            t.assigned_to_id,
            u.email AS assigned_to_email,
            u.full_name AS assigned_to_name,
            t.created_at,
            t.updated_at
        FROM tasks t
        LEFT JOIN users u ON u.id = t.assigned_to_id
        WHERE t.id = ?
        "#,
    )
    .bind(task_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Task '{task_id}' not found.")))
}

pub async fn create_task(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Json(payload): Json<CreateTaskRequest>,
) -> AppResult<(StatusCode, Json<TaskResponseDto>)> {
    let title = payload.title.trim();
    if title.is_empty() {
        return Err(AppError::BadRequest("Task title is required.".to_string()));
    }

    let assignee = if payload
        .assigned_to_id
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty())
        || payload
            .assigned_to_email
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
    {
        Some(
            resolve_user(
                &state,
                payload.assigned_to_id.as_deref(),
                payload.assigned_to_email.as_deref(),
            )
            .await?,
        )
    } else {
        None
    };

    let task_id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let status = payload.status.as_str();
    let priority = payload.priority.as_str();
    let assigned_to_id = assignee.as_ref().map(|u| u.id.as_str());

    sqlx::query(
        r#"
        INSERT INTO tasks (id, title, description, status, priority, created_by_id, assigned_to_id, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&task_id)
    .bind(title)
    .bind(payload.description.trim())
    .bind(status)
    .bind(priority)
    .bind(&admin.id)
    .bind(assigned_to_id)
    .bind(&now)
    .bind(&now)
    .execute(&state.pool)
    .await?;

    if let Some(ref user) = assignee {
        state.cache.invalidate_user(&user.id).await;
    }

    let created = fetch_task_with_assignee(&state, &task_id).await?;
    Ok((StatusCode::CREATED, Json(to_task_response(created))))
}

pub async fn list_all_tasks(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> AppResult<Json<Vec<TaskResponseDto>>> {
    let rows = sqlx::query_as::<_, TaskWithAssignee>(
        r#"
        SELECT
            t.id,
            t.title,
            t.description,
            t.status,
            t.priority,
            t.created_by_id,
            t.assigned_to_id,
            u.email AS assigned_to_email,
            u.full_name AS assigned_to_name,
            t.created_at,
            t.updated_at
        FROM tasks t
        LEFT JOIN users u ON u.id = t.assigned_to_id
        ORDER BY t.created_at ASC, t.title ASC
        "#,
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(rows.into_iter().map(to_task_response).collect()))
}

pub async fn assign_tasks(
    State(state): State<AppState>,
    _admin: AdminUser,
    Json(payload): Json<AssignTasksRequest>,
) -> AppResult<Json<AssignTasksResponse>> {
    let task_ids: Vec<String> = payload
        .task_ids
        .into_iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect();

    if task_ids.is_empty() {
        return Err(AppError::BadRequest(
            "At least one task_id must be provided.".to_string(),
        ));
    }

    let target_user = resolve_user(
        &state,
        payload.assigned_to_id.as_deref(),
        payload.assigned_to_email.as_deref(),
    )
    .await?;

    let mut tx = state.pool.begin().await?;
    let mut affected_users: HashSet<String> = HashSet::new();
    affected_users.insert(target_user.id.clone());

    let now = Utc::now().to_rfc3339();
    for task_id in &task_ids {
        let existing = sqlx::query_as::<_, Task>(
            r#"
            SELECT id, title, description, status, priority, created_by_id, assigned_to_id, created_at, updated_at
            FROM tasks
            WHERE id = ?
            "#,
        )
        .bind(task_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Task '{task_id}' not found.")))?;

        if let Some(prev_user_id) = existing.assigned_to_id {
            affected_users.insert(prev_user_id);
        }

        sqlx::query(
            r#"
            UPDATE tasks
            SET assigned_to_id = ?, updated_at = ?
            WHERE id = ?
            "#,
        )
        .bind(&target_user.id)
        .bind(&now)
        .bind(task_id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    let user_ids: Vec<String> = affected_users.into_iter().collect();
    state.cache.invalidate_users(&user_ids).await;

    let mut updated_tasks = Vec::with_capacity(task_ids.len());
    for task_id in &task_ids {
        updated_tasks.push(to_task_response(
            fetch_task_with_assignee(&state, task_id).await?,
        ));
    }

    let updated_count = updated_tasks.len();
    Ok(Json(AssignTasksResponse {
        message: format!("Assigned {} task(s) to {}.", updated_count, target_user.email),
        assigned_to: target_user.email,
        updated_count,
        tasks: updated_tasks,
    }))
}

pub async fn update_task(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path(task_id): Path<String>,
    Json(payload): Json<UpdateTaskRequest>,
) -> AppResult<Json<TaskResponseDto>> {
    let existing = sqlx::query_as::<_, Task>(
        r#"
        SELECT id, title, description, status, priority, created_by_id, assigned_to_id, created_at, updated_at
        FROM tasks
        WHERE id = ?
        "#,
    )
    .bind(&task_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Task '{task_id}' not found.")))?;

    let mut affected_users: HashSet<String> = HashSet::new();
    if let Some(ref prev_id) = existing.assigned_to_id {
        affected_users.insert(prev_id.clone());
    }

    let new_title = match payload.title {
        Some(t) => {
            let trimmed = t.trim();
            if trimmed.is_empty() {
                return Err(AppError::BadRequest(
                    "Task title cannot be empty.".to_string(),
                ));
            }
            trimmed.to_string()
        }
        None => existing.title,
    };

    let new_description = payload
        .description
        .map(|d| d.trim().to_string())
        .unwrap_or(existing.description);

    let new_status = payload
        .status
        .map(|s| s.as_str().to_string())
        .unwrap_or(existing.status);

    let new_priority = payload
        .priority
        .map(|p| p.as_str().to_string())
        .unwrap_or(existing.priority);

    let new_assigned_to_id = if payload.unassign {
        None
    } else if payload
        .assigned_to_id
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty())
        || payload
            .assigned_to_email
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
    {
        let target = resolve_user(
            &state,
            payload.assigned_to_id.as_deref(),
            payload.assigned_to_email.as_deref(),
        )
        .await?;
        affected_users.insert(target.id.clone());
        Some(target.id)
    } else {
        existing.assigned_to_id
    };

    let now = Utc::now().to_rfc3339();
    sqlx::query(
        r#"
        UPDATE tasks
        SET title = ?, description = ?, status = ?, priority = ?, assigned_to_id = ?, updated_at = ?
        WHERE id = ?
        "#,
    )
    .bind(&new_title)
    .bind(&new_description)
    .bind(&new_status)
    .bind(&new_priority)
    .bind(&new_assigned_to_id)
    .bind(&now)
    .bind(&task_id)
    .execute(&state.pool)
    .await?;

    let user_ids: Vec<String> = affected_users.into_iter().collect();
    state.cache.invalidate_users(&user_ids).await;

    let updated = fetch_task_with_assignee(&state, &task_id).await?;
    Ok(Json(to_task_response(updated)))
}

pub async fn delete_task(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path(task_id): Path<String>,
) -> AppResult<StatusCode> {
    let existing = sqlx::query_as::<_, Task>(
        r#"
        SELECT id, title, description, status, priority, created_by_id, assigned_to_id, created_at, updated_at
        FROM tasks
        WHERE id = ?
        "#,
    )
    .bind(&task_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Task '{task_id}' not found.")))?;

    sqlx::query("DELETE FROM tasks WHERE id = ?")
        .bind(&task_id)
        .execute(&state.pool)
        .await?;

    if let Some(prev_user_id) = existing.assigned_to_id {
        state.cache.invalidate_user(&prev_user_id).await;
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn view_my_tasks(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> AppResult<Json<ViewMyTasksResponse>> {
    if let Some(cached) = state.cache.get_user_tasks(&auth_user.id).await {
        return Ok(Json(ViewMyTasksResponse {
            user: cached.user,
            tasks: cached.tasks,
            summary: cached.summary,
            cache: CacheMetadataDto { hit: true },
        }));
    }

    let rows = sqlx::query_as::<_, TaskWithAssignee>(
        r#"
        SELECT
            t.id,
            t.title,
            t.description,
            t.status,
            t.priority,
            t.created_by_id,
            t.assigned_to_id,
            u.email AS assigned_to_email,
            u.full_name AS assigned_to_name,
            t.created_at,
            t.updated_at
        FROM tasks t
        LEFT JOIN users u ON u.id = t.assigned_to_id
        WHERE t.assigned_to_id = ?
        ORDER BY
            CASE t.priority
                WHEN 'high' THEN 1
                WHEN 'medium' THEN 2
                WHEN 'low' THEN 3
                ELSE 4
            END,
            t.created_at ASC
        "#,
    )
    .bind(&auth_user.id)
    .fetch_all(&state.pool)
    .await?;

    let tasks: Vec<MyTaskItemDto> = rows
        .into_iter()
        .map(|row| MyTaskItemDto {
            id: row.id,
            title: row.title,
            description: row.description,
            status: row.status,
            priority: row.priority,
            assigned_to: row
                .assigned_to_email
                .unwrap_or_else(|| auth_user.email.clone()),
        })
        .collect();

    let payload = ViewMyTasksPayload {
        user: MyTasksUserDto {
            email: auth_user.email.clone(),
            role: auth_user.role.as_str().to_string(),
        },
        summary: MyTasksSummaryDto {
            total_assigned_tasks: tasks.len(),
        },
        tasks,
    };

    state
        .cache
        .set_user_tasks(&auth_user.id, payload.clone())
        .await;

    Ok(Json(ViewMyTasksResponse {
        user: payload.user,
        tasks: payload.tasks,
        summary: payload.summary,
        cache: CacheMetadataDto { hit: false },
    }))
}
