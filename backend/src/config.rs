use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub app_env: String,
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_expiry_hours: i64,
    pub two_fa_expiry_seconds: i64,
    pub two_fa_pepper: String,
    pub cache_ttl_seconds: u64,
    pub cors_origin: String,
    pub seed_admin_email: String,
    pub seed_admin_password: String,
    pub seed_admin_name: String,
    pub seed_staff_email: String,
    pub seed_staff_password: String,
    pub seed_staff_name: String,
}

impl Config {
    pub fn from_env() -> Self {
        let app_env = env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());
        let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port = env::var("PORT")
            .ok()
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(8080);
        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "sqlite://task_manager.db?mode=rwc".to_string());
        let jwt_secret = env::var("JWT_SECRET")
            .unwrap_or_else(|_| "dev-only-jwt-secret-change-in-production-min-32-chars".to_string());
        let jwt_expiry_hours = env::var("JWT_EXPIRY_HOURS")
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(24);
        let two_fa_expiry_seconds = env::var("TWO_FA_EXPIRY_SECONDS")
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(300);
        let two_fa_pepper = env::var("TWO_FA_PEPPER")
            .unwrap_or_else(|_| "dev-only-two-fa-pepper-change-in-production".to_string());
        let cache_ttl_seconds = env::var("CACHE_TTL_SECONDS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(300);
        let cors_origin =
            env::var("CORS_ORIGIN").unwrap_or_else(|_| "http://localhost:5173".to_string());

        let seed_admin_email =
            env::var("SEED_ADMIN_EMAIL").unwrap_or_else(|_| "admin@example.com".to_string());
        let seed_admin_password =
            env::var("SEED_ADMIN_PASSWORD").unwrap_or_else(|_| "Admin123!".to_string());
        let seed_admin_name =
            env::var("SEED_ADMIN_NAME").unwrap_or_else(|_| "Admin User".to_string());

        let seed_staff_email =
            env::var("SEED_STAFF_EMAIL").unwrap_or_else(|_| "jamesbond@example.com".to_string());
        let seed_staff_password =
            env::var("SEED_STAFF_PASSWORD").unwrap_or_else(|_| "Bond007!".to_string());
        let seed_staff_name =
            env::var("SEED_STAFF_NAME").unwrap_or_else(|_| "James Bond".to_string());

        Self {
            app_env,
            host,
            port,
            database_url,
            jwt_secret,
            jwt_expiry_hours,
            two_fa_expiry_seconds,
            two_fa_pepper,
            cache_ttl_seconds,
            cors_origin,
            seed_admin_email,
            seed_admin_password,
            seed_admin_name,
            seed_staff_email,
            seed_staff_password,
            seed_staff_name,
        }
    }

    pub fn is_dev(&self) -> bool {
        self.app_env.eq_ignore_ascii_case("development")
            || self.app_env.eq_ignore_ascii_case("dev")
            || self.app_env.eq_ignore_ascii_case("test")
    }
}
