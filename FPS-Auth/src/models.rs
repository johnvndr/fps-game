use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub user_id: Uuid,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub is_verified: bool,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub last_login: Option<DateTime<Utc>>,
    pub failed_login_attempts: u32,
    pub locked_until: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub user_id: Uuid,
    pub username: String,
    pub expires_in: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenClaims {
    pub sub: String, // user_id
    pub username: String,
    pub exp: usize,
    pub iat: usize,
    pub iss: String,
    pub token_type: TokenType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TokenType {
    Access,
    Refresh,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResponse {
    pub success: bool,
    pub message: String,
    pub data: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamoAuthItem {
    pub pk: String,      // AUTH#{user_id} or EMAIL#{email}
    pub sk: String,      // USER or TOKEN#{token_id}
    pub gsi1pk: Option<String>, // USERNAME#{username}
    pub gsi1sk: Option<String>, // USER
    pub ttl: Option<u64>, // For tokens
    pub data: serde_json::Value,
}

impl User {
    pub fn new(username: String, email: String, password_hash: String) -> Self {
        Self {
            user_id: Uuid::new_v4(),
            username,
            email,
            password_hash,
            is_verified: false,
            is_active: true,
            created_at: Utc::now(),
            last_login: None,
            failed_login_attempts: 0,
            locked_until: None,
        }
    }

    pub fn is_locked(&self) -> bool {
        if let Some(locked_until) = self.locked_until {
            Utc::now() < locked_until
        } else {
            false
        }
    }

    pub fn to_dynamo_item(&self) -> DynamoAuthItem {
        DynamoAuthItem {
            pk: format!("AUTH#{}", self.user_id),
            sk: "USER".to_string(),
            gsi1pk: Some(format!("USERNAME#{}", self.username)),
            gsi1sk: Some("USER".to_string()),
            ttl: None,
            data: serde_json::to_value(self).unwrap(),
        }
    }

    pub fn email_index_item(&self) -> DynamoAuthItem {
        DynamoAuthItem {
            pk: format!("EMAIL#{}", self.email),
            sk: "USER".to_string(),
            gsi1pk: None,
            gsi1sk: None,
            ttl: None,
            data: serde_json::json!({
                "user_id": self.user_id,
                "username": self.username
            }),
        }
    }
}

impl TokenClaims {
    pub fn new_access_token(user_id: Uuid, username: String, expiry_hours: u32, issuer: String) -> Self {
        let now = Utc::now().timestamp() as usize;
        let exp = now + (expiry_hours as usize * 3600);

        Self {
            sub: user_id.to_string(),
            username,
            exp,
            iat: now,
            iss: issuer,
            token_type: TokenType::Access,
        }
    }

    pub fn new_refresh_token(user_id: Uuid, username: String, expiry_days: u32, issuer: String) -> Self {
        let now = Utc::now().timestamp() as usize;
        let exp = now + (expiry_days as usize * 24 * 3600);

        Self {
            sub: user_id.to_string(),
            username,
            exp,
            iat: now,
            iss: issuer,
            token_type: TokenType::Refresh,
        }
    }

    pub fn is_expired(&self) -> bool {
        let now = Utc::now().timestamp() as usize;
        now >= self.exp
    }
}

impl AuthResponse {
    pub fn success(message: &str, data: Option<serde_json::Value>) -> Self {
        Self {
            success: true,
            message: message.to_string(),
            data,
        }
    }

    pub fn error(message: &str) -> Self {
        Self {
            success: false,
            message: message.to_string(),
            data: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_creation() {
        let user = User::new(
            "testuser".to_string(),
            "test@example.com".to_string(),
            "hashed_password".to_string(),
        );

        assert_eq!(user.username, "testuser");
        assert_eq!(user.email, "test@example.com");
        assert!(!user.is_verified);
        assert!(user.is_active);
        assert_eq!(user.failed_login_attempts, 0);
    }

    #[test]
    fn test_token_claims_expiry() {
        let claims = TokenClaims::new_access_token(
            Uuid::new_v4(),
            "testuser".to_string(),
            1,
            "fps-game".to_string(),
        );

        assert!(!claims.is_expired());
        assert_eq!(claims.iss, "fps-game");
    }

    #[test]
    fn test_user_lock_status() {
        let mut user = User::new(
            "testuser".to_string(),
            "test@example.com".to_string(),
            "hashed_password".to_string(),
        );

        assert!(!user.is_locked());

        user.locked_until = Some(Utc::now() + chrono::Duration::hours(1));
        assert!(user.is_locked());
    }

    #[test]
    fn test_dynamo_item_conversion() {
        let user = User::new(
            "testuser".to_string(),
            "test@example.com".to_string(),
            "hashed_password".to_string(),
        );

        let item = user.to_dynamo_item();
        assert!(item.pk.starts_with("AUTH#"));
        assert_eq!(item.sk, "USER");
        assert!(item.gsi1pk.is_some());
    }
}