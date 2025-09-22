use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    pub jwt: JwtConfig,
    pub password: PasswordConfig,
    pub aws: AwsConfig,
    pub logging: LoggingConfig,
    pub rate_limiting: RateLimitConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwtConfig {
    pub secret: String,
    pub access_token_expiry_hours: u32,
    pub refresh_token_expiry_days: u32,
    pub issuer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordConfig {
    pub min_length: usize,
    pub bcrypt_cost: u32,
    pub require_special_chars: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AwsConfig {
    pub region: String,
    pub table_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitConfig {
    pub login_attempts_per_hour: u32,
    pub registration_attempts_per_hour: u32,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            jwt: JwtConfig {
                secret: "your-secret-key-change-in-production".to_string(),
                access_token_expiry_hours: 1,
                refresh_token_expiry_days: 30,
                issuer: "fps-game".to_string(),
            },
            password: PasswordConfig {
                min_length: 8,
                bcrypt_cost: 12,
                require_special_chars: true,
            },
            aws: AwsConfig {
                region: "us-east-1".to_string(),
                table_name: "fps-game-data".to_string(),
            },
            logging: LoggingConfig {
                level: "info".to_string(),
            },
            rate_limiting: RateLimitConfig {
                login_attempts_per_hour: 10,
                registration_attempts_per_hour: 5,
            },
        }
    }
}

impl AuthConfig {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let mut config = Self::default();

        // Load from JSON file if exists
        if let Ok(json_str) = std::fs::read_to_string("auth-config.json") {
            config = serde_json::from_str(&json_str)?;
        }

        // Override with environment variables
        if let Ok(secret) = env::var("AUTH_JWT_SECRET") {
            config.jwt.secret = secret;
        }
        if let Ok(expiry) = env::var("AUTH_ACCESS_TOKEN_EXPIRY_HOURS") {
            config.jwt.access_token_expiry_hours = expiry.parse()?;
        }
        if let Ok(refresh_expiry) = env::var("AUTH_REFRESH_TOKEN_EXPIRY_DAYS") {
            config.jwt.refresh_token_expiry_days = refresh_expiry.parse()?;
        }
        if let Ok(min_length) = env::var("AUTH_PASSWORD_MIN_LENGTH") {
            config.password.min_length = min_length.parse()?;
        }
        if let Ok(cost) = env::var("AUTH_BCRYPT_COST") {
            config.password.bcrypt_cost = cost.parse()?;
        }
        if let Ok(region) = env::var("AUTH_AWS_REGION") {
            config.aws.region = region;
        }
        if let Ok(table_name) = env::var("AUTH_TABLE_NAME") {
            config.aws.table_name = table_name;
        }
        if let Ok(log_level) = env::var("AUTH_LOG_LEVEL") {
            config.logging.level = log_level;
        }
        if let Ok(login_attempts) = env::var("AUTH_LOGIN_ATTEMPTS_PER_HOUR") {
            config.rate_limiting.login_attempts_per_hour = login_attempts.parse()?;
        }

        Ok(config)
    }
}