use crate::config::AuthConfig;
use crate::models::{AuthResponse, DynamoAuthItem, LoginRequest, LoginResponse, RegisterRequest, TokenClaims, TokenType, User};
use aws_sdk_dynamodb::{Client, Error as DynamoError};
use aws_sdk_dynamodb::types::AttributeValue;
use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use std::collections::HashMap;
use tracing::{debug, error, info, warn};
use uuid::Uuid;

pub struct AuthService {
    client: Client,
    config: AuthConfig,
}

impl AuthService {
    pub async fn new(config: AuthConfig) -> Result<Self, Box<dyn std::error::Error>> {
        let aws_config = aws_config::from_env()
            .region(config.aws.region.clone())
            .load()
            .await;
        
        let client = Client::new(&aws_config);
        
        Ok(Self { client, config })
    }

    pub async fn register(&self, request: RegisterRequest) -> Result<AuthResponse, Box<dyn std::error::Error>> {
        // Validate password
        if !self.is_valid_password(&request.password) {
            return Ok(AuthResponse::error("Password does not meet requirements"));
        }

        // Check if email already exists
        if self.email_exists(&request.email).await? {
            return Ok(AuthResponse::error("Email already registered"));
        }

        // Check if username already exists
        if self.username_exists(&request.username).await? {
            return Ok(AuthResponse::error("Username already taken"));
        }

        // Hash password
        let password_hash = hash(&request.password, self.config.password.bcrypt_cost)?;

        // Create user
        let user = User::new(request.username, request.email, password_hash);
        
        // Save to database
        self.save_user(&user).await?;

        info!("User registered successfully: {}", user.user_id);
        Ok(AuthResponse::success("User registered successfully", Some(serde_json::json!({
            "user_id": user.user_id,
            "username": user.username
        }))))
    }

    pub async fn login(&self, request: LoginRequest) -> Result<AuthResponse, Box<dyn std::error::Error>> {
        // Get user by email
        let mut user = match self.get_user_by_email(&request.email).await? {
            Some(user) => user,
            None => return Ok(AuthResponse::error("Invalid credentials")),
        };

        // Check if account is locked
        if user.is_locked() {
            warn!("Login attempt on locked account: {}", user.email);
            return Ok(AuthResponse::error("Account is temporarily locked"));
        }

        // Verify password
        if !verify(&request.password, &user.password_hash)? {
            // Increment failed attempts
            user.failed_login_attempts += 1;
            
            // Lock account after too many failures
            if user.failed_login_attempts >= 5 {
                user.locked_until = Some(Utc::now() + Duration::hours(1));
                warn!("Account locked due to failed attempts: {}", user.email);
            }
            
            self.update_user_login_attempts(&user).await?;
            return Ok(AuthResponse::error("Invalid credentials"));
        }

        // Reset failed attempts on successful login
        user.failed_login_attempts = 0;
        user.locked_until = None;
        user.last_login = Some(Utc::now());
        self.update_user_login_attempts(&user).await?;

        // Generate tokens
        let access_token = self.generate_access_token(&user)?;
        let refresh_token = self.generate_refresh_token(&user)?;

        let response = LoginResponse {
            access_token,
            refresh_token,
            user_id: user.user_id,
            username: user.username,
            expires_in: self.config.jwt.access_token_expiry_hours as u64 * 3600,
        };

        info!("User logged in successfully: {}", user.user_id);
        Ok(AuthResponse::success("Login successful", Some(serde_json::to_value(response)?)))
    }

    pub async fn refresh_token(&self, refresh_token: &str) -> Result<AuthResponse, Box<dyn std::error::Error>> {
        // Validate refresh token
        let claims = match self.validate_token(refresh_token) {
            Ok(claims) => claims,
            Err(_) => return Ok(AuthResponse::error("Invalid refresh token")),
        };

        // Check token type
        if !matches!(claims.token_type, TokenType::Refresh) {
            return Ok(AuthResponse::error("Invalid token type"));
        }

        // Get user
        let user_id: Uuid = claims.sub.parse()?;
        let user = match self.get_user_by_id(user_id).await? {
            Some(user) => user,
            None => return Ok(AuthResponse::error("User not found")),
        };

        // Generate new access token
        let access_token = self.generate_access_token(&user)?;

        let response = serde_json::json!({
            "access_token": access_token,
            "expires_in": self.config.jwt.access_token_expiry_hours as u64 * 3600
        });

        Ok(AuthResponse::success("Token refreshed", Some(response)))
    }

    pub fn validate_token(&self, token: &str) -> Result<TokenClaims, jsonwebtoken::errors::Error> {
        let key = DecodingKey::from_secret(self.config.jwt.secret.as_ref());
        let validation = Validation::default();
        
        let token_data = decode::<TokenClaims>(token, &key, &validation)?;
        Ok(token_data.claims)
    }

    // Private helper methods
    async fn save_user(&self, user: &User) -> Result<(), DynamoError> {
        // Save main user record
        let user_item = user.to_dynamo_item();
        self.put_dynamo_item(user_item).await?;

        // Save email index
        let email_item = user.email_index_item();
        self.put_dynamo_item(email_item).await?;

        Ok(())
    }

    async fn get_user_by_email(&self, email: &str) -> Result<Option<User>, Box<dyn std::error::Error>> {
        let pk = format!("EMAIL#{}", email);
        let sk = "USER".to_string();

        let result = self.client
            .get_item()
            .table_name(&self.config.aws.table_name)
            .key("pk", AttributeValue::S(pk))
            .key("sk", AttributeValue::S(sk))
            .send()
            .await?;

        if let Some(item) = result.item {
            if let Some(user_id_attr) = item.get("data") {
                if let AttributeValue::S(data_str) = user_id_attr {
                    let data: serde_json::Value = serde_json::from_str(data_str)?;
                    if let Some(user_id_str) = data["user_id"].as_str() {
                        let user_id: Uuid = user_id_str.parse()?;
                        return self.get_user_by_id(user_id).await;
                    }
                }
            }
        }

        Ok(None)
    }

    async fn get_user_by_id(&self, user_id: Uuid) -> Result<Option<User>, Box<dyn std::error::Error>> {
        let pk = format!("AUTH#{}", user_id);
        let sk = "USER".to_string();

        let result = self.client
            .get_item()
            .table_name(&self.config.aws.table_name)
            .key("pk", AttributeValue::S(pk))
            .key("sk", AttributeValue::S(sk))
            .send()
            .await?;

        if let Some(item) = result.item {
            if let Some(data_attr) = item.get("data") {
                if let AttributeValue::S(data_str) = data_attr {
                    let user: User = serde_json::from_str(data_str)?;
                    return Ok(Some(user));
                }
            }
        }

        Ok(None)
    }

    async fn email_exists(&self, email: &str) -> Result<bool, Box<dyn std::error::Error>> {
        let user = self.get_user_by_email(email).await?;
        Ok(user.is_some())
    }

    async fn username_exists(&self, username: &str) -> Result<bool, Box<dyn std::error::Error>> {
        let result = self.client
            .query()
            .table_name(&self.config.aws.table_name)
            .index_name("GSI1")
            .key_condition_expression("gsi1pk = :gsi1pk")
            .expression_attribute_values(":gsi1pk", AttributeValue::S(format!("USERNAME#{}", username)))
            .limit(1)
            .send()
            .await?;

        Ok(result.items.map_or(false, |items| !items.is_empty()))
    }

    async fn update_user_login_attempts(&self, user: &User) -> Result<(), DynamoError> {
        let pk = format!("AUTH#{}", user.user_id);
        let sk = "USER".to_string();

        let mut update_expression = "SET failed_login_attempts = :attempts".to_string();
        let mut expression_attribute_values = HashMap::new();
        expression_attribute_values.insert(":attempts".to_string(), 
            AttributeValue::N(user.failed_login_attempts.to_string()));

        if let Some(locked_until) = user.locked_until {
            update_expression.push_str(", locked_until = :locked_until");
            expression_attribute_values.insert(":locked_until".to_string(), 
                AttributeValue::S(locked_until.to_rfc3339()));
        }

        if user.last_login.is_some() {
            update_expression.push_str(", last_login = :last_login");
            expression_attribute_values.insert(":last_login".to_string(), 
                AttributeValue::S(user.last_login.unwrap().to_rfc3339()));
        }

        self.client
            .update_item()
            .table_name(&self.config.aws.table_name)
            .key("pk", AttributeValue::S(pk))
            .key("sk", AttributeValue::S(sk))
            .update_expression(update_expression)
            .set_expression_attribute_values(Some(expression_attribute_values))
            .send()
            .await?;

        Ok(())
    }

    fn generate_access_token(&self, user: &User) -> Result<String, jsonwebtoken::errors::Error> {
        let claims = TokenClaims::new_access_token(
            user.user_id,
            user.username.clone(),
            self.config.jwt.access_token_expiry_hours,
            self.config.jwt.issuer.clone(),
        );

        let key = EncodingKey::from_secret(self.config.jwt.secret.as_ref());
        encode(&Header::default(), &claims, &key)
    }

    fn generate_refresh_token(&self, user: &User) -> Result<String, jsonwebtoken::errors::Error> {
        let claims = TokenClaims::new_refresh_token(
            user.user_id,
            user.username.clone(),
            self.config.jwt.refresh_token_expiry_days,
            self.config.jwt.issuer.clone(),
        );

        let key = EncodingKey::from_secret(self.config.jwt.secret.as_ref());
        encode(&Header::default(), &claims, &key)
    }

    fn is_valid_password(&self, password: &str) -> bool {
        if password.len() < self.config.password.min_length {
            return false;
        }

        if self.config.password.require_special_chars {
            let has_special = password.chars().any(|c| "!@#$%^&*()_+-=[]{}|;:,.<>?".contains(c));
            let has_digit = password.chars().any(|c| c.is_ascii_digit());
            let has_upper = password.chars().any(|c| c.is_ascii_uppercase());
            let has_lower = password.chars().any(|c| c.is_ascii_lowercase());

            return has_special && has_digit && has_upper && has_lower;
        }

        true
    }

    async fn put_dynamo_item(&self, item: DynamoAuthItem) -> Result<(), DynamoError> {
        let mut attributes = HashMap::new();
        attributes.insert("pk".to_string(), AttributeValue::S(item.pk));
        attributes.insert("sk".to_string(), AttributeValue::S(item.sk));
        
        if let Some(gsi1pk) = item.gsi1pk {
            attributes.insert("gsi1pk".to_string(), AttributeValue::S(gsi1pk));
        }
        if let Some(gsi1sk) = item.gsi1sk {
            attributes.insert("gsi1sk".to_string(), AttributeValue::S(gsi1sk));
        }
        if let Some(ttl) = item.ttl {
            attributes.insert("ttl".to_string(), AttributeValue::N(ttl.to_string()));
        }
        
        attributes.insert("data".to_string(), AttributeValue::S(item.data.to_string()));

        self.client
            .put_item()
            .table_name(&self.config.aws.table_name)
            .set_item(Some(attributes))
            .send()
            .await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_validation() {
        let config = AuthConfig::default();
        let auth_service = AuthService { 
            client: Client::from_conf(aws_sdk_dynamodb::Config::builder().build()),
            config: config.clone()
        };

        // Valid password
        assert!(auth_service.is_valid_password("Password123!"));
        
        // Too short
        assert!(!auth_service.is_valid_password("Pass1!"));
        
        // Missing special character
        assert!(!auth_service.is_valid_password("Password123"));
    }

    #[test]
    fn test_token_generation() {
        let config = AuthConfig::default();
        let auth_service = AuthService { 
            client: Client::from_conf(aws_sdk_dynamodb::Config::builder().build()),
            config: config.clone()
        };

        let user = User::new(
            "testuser".to_string(),
            "test@example.com".to_string(),
            "hashed_password".to_string(),
        );

        let token = auth_service.generate_access_token(&user);
        assert!(token.is_ok());

        let refresh_token = auth_service.generate_refresh_token(&user);
        assert!(refresh_token.is_ok());
    }
}