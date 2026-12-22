use serde::{Deserialize, Serialize};

use crate::models::{TaskPriority, TaskStatus};

#[derive(Debug, Serialize)]
pub struct UserPublicDto {
    pub id: String,
    pub full_name: String,
    pub email: String,
    pub role: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginChallengeResponse {
    pub login_challenge_id: String,
    pub email: String,
    pub expires_in_seconds: i64,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct Verify2faRequest {
    pub login_challenge_id: String,
    pub code: String,
}

#[derive(Debug, Serialize)]
pub struct AuthTokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in_seconds: i64,
    pub user: UserPublicDto,
}

#[derive(Debug, Serialize)]
pub struct SeedUsersResponse {
    pub message: String,
    pub users: Vec<UserPublicDto>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub status: TaskStatus,
    #[serde(default)]
    pub priority: TaskPriority,
    pub assigned_to_id: Option<String>,
    pub assigned_to_email: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTaskRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<TaskStatus>,
    pub priority: Option<TaskPriority>,
    pub assigned_to_id: Option<String>,
    pub assigned_to_email: Option<String>,
    #[serde(default)]
    pub unassign: bool,
}

#[derive(Debug, Deserialize)]
pub struct AssignTasksRequest {
    pub task_ids: Vec<String>,
    pub assigned_to_id: Option<String>,
    pub assigned_to_email: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TaskResponseDto {
    pub id: String,
    pub title: String,
    pub description: String,
    pub status: String,
    pub priority: String,
    pub created_by_id: String,
    pub assigned_to_id: Option<String>,
    pub assigned_to_email: Option<String>,
    pub assigned_to_name: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct AssignTasksResponse {
    pub message: String,
    pub assigned_to: String,
    pub updated_count: usize,
    pub tasks: Vec<TaskResponseDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MyTasksUserDto {
    pub email: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MyTaskItemDto {
    pub id: String,
    pub title: String,
    pub description: String,
    pub status: String,
    pub priority: String,
    pub assigned_to: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MyTasksSummaryDto {
    pub total_assigned_tasks: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheMetadataDto {
    pub hit: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViewMyTasksPayload {
    pub user: MyTasksUserDto,
    pub tasks: Vec<MyTaskItemDto>,
    pub summary: MyTasksSummaryDto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViewMyTasksResponse {
    pub user: MyTasksUserDto,
    pub tasks: Vec<MyTaskItemDto>,
    pub summary: MyTasksSummaryDto,
    pub cache: CacheMetadataDto,
}

#[derive(Debug, Deserialize)]
pub struct DevEmailQuery {
    pub email: Option<String>,
}
