use std::{collections::VecDeque, sync::Arc};

use chrono::Utc;
use serde::Serialize;
use sqlx::SqlitePool;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::{error::AppResult, models::EmailLog};

const MAX_DEV_MAILBOX_ENTRIES: usize = 100;

/// In-memory representation of a sent 2FA email used ONLY in development/test mode.
/// The plaintext verification code is intentionally NOT persisted to SQLite.
#[derive(Debug, Clone, Serialize)]
pub struct DevEmailEntry {
    pub id: String,
    pub challenge_id: String,
    pub recipient_email: String,
    pub subject: String,
    pub verification_code: String,
    pub expires_at: String,
    pub created_at: String,
}

#[derive(Clone)]
pub struct EmailService {
    is_dev: bool,
    dev_mailbox: Arc<RwLock<VecDeque<DevEmailEntry>>>,
}

impl EmailService {
    pub fn new(is_dev: bool) -> Self {
        Self {
            is_dev,
            dev_mailbox: Arc::new(RwLock::new(VecDeque::new())),
        }
    }

    /// Logs the email event to SQLite with a MASKED body (no plaintext OTP stored in DB).
    /// In development mode, prints the code to console and keeps it in an in-memory mailbox
    /// exposed via `GET /dev/email-logs/latest`.
    pub async fn send_two_factor_code(
        &self,
        pool: &SqlitePool,
        challenge_id: &str,
        recipient_email: &str,
        code: &str,
        expires_at: &str,
        expires_in_seconds: i64,
    ) -> AppResult<()> {
        let id = Uuid::new_v4().to_string();
        let created_at = Utc::now().to_rfc3339();
        let subject = "Your Task Manager 2FA Verification Code".to_string();
        let minutes = (expires_in_seconds + 59) / 60;
        let masked_body = format!(
            "Your one-time verification code is: ****** (expires in {} minute(s) at {}).",
            minutes, expires_at
        );

        sqlx::query(
            r#"
            INSERT INTO email_logs (id, challenge_id, recipient_email, subject, body, created_at)
            VALUES (?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&id)
        .bind(challenge_id)
        .bind(recipient_email)
        .bind(&subject)
        .bind(&masked_body)
        .bind(&created_at)
        .execute(pool)
        .await?;

        if self.is_dev {
            tracing::info!(
                recipient = %recipient_email,
                challenge_id = %challenge_id,
                verification_code = %code,
                expires_at = %expires_at,
                "[DEV EMAIL] 2FA verification code issued"
            );

            let mut mailbox = self.dev_mailbox.write().await;
            mailbox.push_front(DevEmailEntry {
                id,
                challenge_id: challenge_id.to_string(),
                recipient_email: recipient_email.to_string(),
                subject,
                verification_code: code.to_string(),
                expires_at: expires_at.to_string(),
                created_at,
            });
            while mailbox.len() > MAX_DEV_MAILBOX_ENTRIES {
                mailbox.pop_back();
            }
        } else {
            tracing::info!(
                recipient = %recipient_email,
                challenge_id = %challenge_id,
                "2FA email event recorded (production mode: code omitted from logs)"
            );
        }

        Ok(())
    }

    pub async fn latest_dev_email(&self, recipient_email: Option<&str>) -> Option<DevEmailEntry> {
        let mailbox = self.dev_mailbox.read().await;
        match recipient_email {
            Some(email) => mailbox
                .iter()
                .find(|entry| entry.recipient_email.eq_ignore_ascii_case(email))
                .cloned(),
            None => mailbox.front().cloned(),
        }
    }

    pub async fn list_email_logs(&self, pool: &SqlitePool) -> AppResult<Vec<EmailLog>> {
        let logs = sqlx::query_as::<_, EmailLog>(
            r#"
            SELECT id, challenge_id, recipient_email, subject, body, created_at
            FROM email_logs
            ORDER BY created_at DESC
            LIMIT 50
            "#,
        )
        .fetch_all(pool)
        .await?;

        Ok(logs)
    }
}
