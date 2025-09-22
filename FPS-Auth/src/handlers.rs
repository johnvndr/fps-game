use crate::auth::AuthService;
use crate::config::AuthConfig;
use crate::models::{LoginRequest, RefreshTokenRequest, RegisterRequest};
use lambda_runtime::{Context, Error};
use serde_json::{json, Value};
use tracing::{error, info};

pub async fn register_handler(event: Value, _context: Context) -> Result<Value, Error> {
    info!("Processing registration request");
    
    let config = AuthConfig::load().map_err(|e| Error::from(e.to_string()))?;
    let auth_service = AuthService::new(config).await.map_err(|e| Error::from(e.to_string()))?;

    let request: RegisterRequest = serde_json::from_value(event).map_err(|e| {
        error!("Failed to parse registration request: {}", e);
        Error::from(e.to_string())
    })?;

    match auth_service.register(request).await {
        Ok(response) => {
            info!("Registration processed successfully");
            Ok(serde_json::to_value(response)?)
        }
        Err(e) => {
            error!("Registration failed: {}", e);
            Err(Error::from(e.to_string()))
        }
    }
}

pub async fn login_handler(event: Value, _context: Context) -> Result<Value, Error> {
    info!("Processing login request");
    
    let config = AuthConfig::load().map_err(|e| Error::from(e.to_string()))?;
    let auth_service = AuthService::new(config).await.map_err(|e| Error::from(e.to_string()))?;

    let request: LoginRequest = serde_json::from_value(event).map_err(|e| {
        error!("Failed to parse login request: {}", e);
        Error::from(e.to_string())
    })?;

    match auth_service.login(request).await {
        Ok(response) => {
            info!("Login processed successfully");
            Ok(serde_json::to_value(response)?)
        }
        Err(e) => {
            error!("Login failed: {}", e);
            Err(Error::from(e.to_string()))
        }
    }
}

pub async fn refresh_handler(event: Value, _context: Context) -> Result<Value, Error> {
    info!("Processing token refresh request");
    
    let config = AuthConfig::load().map_err(|e| Error::from(e.to_string()))?;
    let auth_service = AuthService::new(config).await.map_err(|e| Error::from(e.to_string()))?;

    let request: RefreshTokenRequest = serde_json::from_value(event).map_err(|e| {
        error!("Failed to parse refresh request: {}", e);
        Error::from(e.to_string())
    })?;

    match auth_service.refresh_token(&request.refresh_token).await {
        Ok(response) => {
            info!("Token refresh processed successfully");
            Ok(serde_json::to_value(response)?)
        }
        Err(e) => {
            error!("Token refresh failed: {}", e);
            Err(Error::from(e.to_string()))
        }
    }
}

pub async fn validate_handler(event: Value, _context: Context) -> Result<Value, Error> {
    info!("Processing token validation request");
    
    let config = AuthConfig::load().map_err(|e| Error::from(e.to_string()))?;
    let auth_service = AuthService::new(config).await.map_err(|e| Error::from(e.to_string()))?;

    let token = event["token"].as_str().ok_or_else(|| {
        error!("Missing token in validation request");
        Error::from("Missing token")
    })?;

    match auth_service.validate_token(token) {
        Ok(claims) => {
            info!("Token validated successfully for user: {}", claims.sub);
            Ok(json!({
                "success": true,
                "valid": true,
                "user_id": claims.sub,
                "username": claims.username,
                "expires_at": claims.exp
            }))
        }
        Err(e) => {
            info!("Token validation failed: {}", e);
            Ok(json!({
                "success": true,
                "valid": false,
                "message": "Invalid or expired token"
            }))
        }
    }
}

pub async fn health_handler(_event: Value, _context: Context) -> Result<Value, Error> {
    info!("Health check requested");
    
    Ok(json!({
        "status": "healthy",
        "service": "fps-auth",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[tokio::test]
    async fn test_health_handler() {
        let event = json!({});
        let context = Context::default();
        
        let result = health_handler(event, context).await;
        assert!(result.is_ok());
        
        let response = result.unwrap();
        assert_eq!(response["status"], "healthy");
        assert_eq!(response["service"], "fps-auth");
    }

    #[test]
    fn test_request_parsing() {
        let register_event = json!({
            "username": "testuser",
            "email": "test@example.com",
            "password": "Password123!"
        });

        let request: Result<RegisterRequest, _> = serde_json::from_value(register_event);
        assert!(request.is_ok());
        
        let req = request.unwrap();
        assert_eq!(req.username, "testuser");
        assert_eq!(req.email, "test@example.com");
    }

    #[test]
    fn test_login_request_parsing() {
        let login_event = json!({
            "email": "test@example.com",
            "password": "Password123!"
        });

        let request: Result<LoginRequest, _> = serde_json::from_value(login_event);
        assert!(request.is_ok());
        
        let req = request.unwrap();
        assert_eq!(req.email, "test@example.com");
    }

    #[test]
    fn test_token_validation_request() {
        let event = json!({
            "token": "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.test"
        });

        let token = event["token"].as_str();
        assert!(token.is_some());
        assert!(token.unwrap().starts_with("eyJ"));
    }
}