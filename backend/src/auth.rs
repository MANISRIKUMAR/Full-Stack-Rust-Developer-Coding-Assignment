use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};
use chrono::{Duration, Utc};
use hmac::{Hmac, Mac};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use subtle::ConstantTimeEq;

use crate::{
    error::{AppError, AppResult},
    models::Role,
    state::AppState,
};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub full_name: String,
    pub role: String,
    pub iat: usize,
    pub exp: usize,
}

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: String,
    pub email: String,
    pub full_name: String,
    pub role: Role,
}

#[derive(Debug, Clone)]
pub struct AdminUser(pub AuthUser);

pub fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("password hashing failed: {e}")))
}

pub fn verify_password(password: &str, hashed: &str) -> AppResult<bool> {
    let parsed_hash =
        PasswordHash::new(hashed).map_err(|e| AppError::Internal(format!("invalid hash: {e}")))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}

/// Generates a cryptographically secure, uniform 6-digit numeric OTP code.
pub fn generate_otp_code() -> String {
    const LIMIT: u32 = (u32::MAX / 1_000_000) * 1_000_000;
    loop {
        let value = OsRng.next_u32();
        if value < LIMIT {
            return format!("{:06}", value % 1_000_000);
        }
    }
}

/// Computes an HMAC-SHA256 hash of a 2FA code bound to its challenge ID and server pepper.
pub fn hash_otp_code(pepper: &str, challenge_id: &str, code: &str) -> AppResult<String> {
    let mut mac = HmacSha256::new_from_slice(pepper.as_bytes())
        .map_err(|e| AppError::Internal(format!("HMAC init failed: {e}")))?;
    mac.update(challenge_id.as_bytes());
    mac.update(b":");
    mac.update(code.trim().as_bytes());
    Ok(hex::encode(mac.finalize().into_bytes()))
}

/// Constant-time verification of a 2FA code against its stored HMAC-SHA256 hex digest.
pub fn verify_otp_code(
    pepper: &str,
    challenge_id: &str,
    code: &str,
    expected_hex: &str,
) -> AppResult<bool> {
    let computed_hex = hash_otp_code(pepper, challenge_id, code)?;
    Ok(computed_hex
        .as_bytes()
        .ct_eq(expected_hex.as_bytes())
        .into())
}

pub fn create_jwt(
    secret: &str,
    expiry_hours: i64,
    user_id: &str,
    email: &str,
    full_name: &str,
    role: &str,
) -> AppResult<(String, i64)> {
    let now = Utc::now();
    let expires_in_seconds = expiry_hours.max(1) * 3600;
    let exp = now + Duration::seconds(expires_in_seconds);

    let claims = Claims {
        sub: user_id.to_string(),
        email: email.to_string(),
        full_name: full_name.to_string(),
        role: role.to_string(),
        iat: now.timestamp() as usize,
        exp: exp.timestamp() as usize,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("JWT creation failed: {e}")))?;

    Ok((token, expires_in_seconds))
}

pub fn decode_jwt(secret: &str, token: &str) -> AppResult<Claims> {
    let validation = Validation::default();
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map_err(|_| AppError::Unauthorized("Invalid or expired access token.".to_string()))?;

    Ok(data.claims)
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| {
                AppError::Unauthorized("Missing Authorization Bearer token.".to_string())
            })?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .or_else(|| auth_header.strip_prefix("bearer "))
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or_else(|| {
                AppError::Unauthorized(
                    "Authorization header must use Bearer <token> format.".to_string(),
                )
            })?;

        let claims = decode_jwt(&state.config.jwt_secret, token)?;
        let role = Role::parse(&claims.role)
            .ok_or_else(|| AppError::Unauthorized("Invalid role in token.".to_string()))?;

        Ok(AuthUser {
            id: claims.sub,
            email: claims.email,
            full_name: claims.full_name,
            role,
        })
    }
}

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = AuthUser::from_request_parts(parts, state).await?;
        if user.role != Role::Admin {
            return Err(AppError::Forbidden(
                "Forbidden: Admin role is required to perform this action.".to_string(),
            ));
        }
        Ok(AdminUser(user))
    }
}
