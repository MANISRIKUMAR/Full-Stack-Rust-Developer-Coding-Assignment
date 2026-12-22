use axum::{extract::State, Json};
use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use crate::{
    auth::{
        create_jwt, generate_otp_code, hash_otp_code, verify_otp_code, verify_password, AuthUser,
    },
    dto::{
        AuthTokenResponse, LoginChallengeResponse, LoginRequest, UserPublicDto, Verify2faRequest,
    },
    error::{AppError, AppResult},
    models::{LoginChallenge, User},
    state::AppState,
};

const MAX_2FA_ATTEMPTS: i64 = 5;

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<LoginChallengeResponse>> {
    let email = payload.email.trim().to_ascii_lowercase();
    if email.is_empty() || payload.password.is_empty() {
        return Err(AppError::BadRequest(
            "Email and password are required.".to_string(),
        ));
    }

    let user = sqlx::query_as::<_, User>(
        r#"
        SELECT id, full_name, email, hashed_password, role, created_at, updated_at
        FROM users
        WHERE email = ?
        "#,
    )
    .bind(&email)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("Invalid email or password.".to_string()))?;

    let password_ok = verify_password(&payload.password, &user.hashed_password)?;
    if !password_ok {
        return Err(AppError::Unauthorized(
            "Invalid email or password.".to_string(),
        ));
    }

    let challenge_id = Uuid::new_v4().to_string();
    let code = generate_otp_code();
    let code_hash = hash_otp_code(&state.config.two_fa_pepper, &challenge_id, &code)?;

    let now = Utc::now();
    let expires_in_seconds = state.config.two_fa_expiry_seconds.max(1);
    let expires_at = (now + Duration::seconds(expires_in_seconds)).to_rfc3339();
    let created_at = now.to_rfc3339();

    sqlx::query(
        r#"
        INSERT INTO login_challenges (id, user_id, code_hash, expires_at, used_at, attempts, created_at)
        VALUES (?, ?, ?, ?, NULL, 0, ?)
        "#,
    )
    .bind(&challenge_id)
    .bind(&user.id)
    .bind(&code_hash)
    .bind(&expires_at)
    .bind(&created_at)
    .execute(&state.pool)
    .await?;

    state
        .email
        .send_two_factor_code(
            &state.pool,
            &challenge_id,
            &user.email,
            &code,
            &expires_at,
            expires_in_seconds,
        )
        .await?;

    Ok(Json(LoginChallengeResponse {
        login_challenge_id: challenge_id,
        email: user.email,
        expires_in_seconds,
        message: "Two-factor verification code sent. Complete verification via POST /auth/verify-2fa."
            .to_string(),
    }))
}

pub async fn verify_2fa(
    State(state): State<AppState>,
    Json(payload): Json<Verify2faRequest>,
) -> AppResult<Json<AuthTokenResponse>> {
    let challenge_id = payload.login_challenge_id.trim();
    let code = payload.code.trim();

    if challenge_id.is_empty() || code.is_empty() {
        return Err(AppError::BadRequest(
            "login_challenge_id and code are required.".to_string(),
        ));
    }

    let challenge = sqlx::query_as::<_, LoginChallenge>(
        r#"
        SELECT id, user_id, code_hash, expires_at, used_at, attempts, created_at
        FROM login_challenges
        WHERE id = ?
        "#,
    )
    .bind(challenge_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("Invalid 2FA challenge.".to_string()))?;

    if challenge.used_at.is_some() {
        return Err(AppError::Unauthorized(
            "This verification code has already been used.".to_string(),
        ));
    }

    let expires_at = DateTime::parse_from_rfc3339(&challenge.expires_at)
        .map_err(|_| AppError::Internal("Stored challenge expiration is invalid.".to_string()))?
        .with_timezone(&Utc);

    if Utc::now() > expires_at {
        return Err(AppError::Unauthorized(
            "This verification code has expired. Please log in again.".to_string(),
        ));
    }

    if challenge.attempts >= MAX_2FA_ATTEMPTS {
        return Err(AppError::Unauthorized(
            "Too many invalid verification attempts. Please log in again.".to_string(),
        ));
    }

    let code_matches = verify_otp_code(
        &state.config.two_fa_pepper,
        &challenge.id,
        code,
        &challenge.code_hash,
    )?;

    if !code_matches {
        sqlx::query("UPDATE login_challenges SET attempts = attempts + 1 WHERE id = ?")
            .bind(&challenge.id)
            .execute(&state.pool)
            .await?;

        return Err(AppError::Unauthorized(
            "Invalid verification code.".to_string(),
        ));
    }

    // Atomically mark the challenge as used so concurrent requests cannot reuse it.
    let used_at = Utc::now().to_rfc3339();
    let update_result = sqlx::query(
        r#"
        UPDATE login_challenges
        SET used_at = ?
        WHERE id = ? AND used_at IS NULL
        "#,
    )
    .bind(&used_at)
    .bind(&challenge.id)
    .execute(&state.pool)
    .await?;

    if update_result.rows_affected() != 1 {
        return Err(AppError::Unauthorized(
            "This verification code has already been used.".to_string(),
        ));
    }

    let user = sqlx::query_as::<_, User>(
        r#"
        SELECT id, full_name, email, hashed_password, role, created_at, updated_at
        FROM users
        WHERE id = ?
        "#,
    )
    .bind(&challenge.user_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("User associated with challenge not found.".to_string()))?;

    let (access_token, expires_in_seconds) = create_jwt(
        &state.config.jwt_secret,
        state.config.jwt_expiry_hours,
        &user.id,
        &user.email,
        &user.full_name,
        &user.role,
    )?;

    Ok(Json(AuthTokenResponse {
        access_token,
        token_type: "Bearer".to_string(),
        expires_in_seconds,
        user: UserPublicDto {
            id: user.id,
            full_name: user.full_name,
            email: user.email,
            role: user.role,
            created_at: user.created_at,
            updated_at: user.updated_at,
        },
    }))
}

pub async fn me(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> AppResult<Json<UserPublicDto>> {
    let user = sqlx::query_as::<_, User>(
        r#"
        SELECT id, full_name, email, hashed_password, role, created_at, updated_at
        FROM users
        WHERE id = ?
        "#,
    )
    .bind(&auth_user.id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("User no longer exists.".to_string()))?;

    Ok(Json(UserPublicDto {
        id: user.id,
        full_name: user.full_name,
        email: user.email,
        role: user.role,
        created_at: user.created_at,
        updated_at: user.updated_at,
    }))
}
