use crate::config::MatchmakingConfig;
use crate::matchmaker::LatencyMatchmaker;
use crate::models::{MatchmakingRequest, MatchmakingResponse, Player};
use lambda_runtime::{Context, Error};
use serde_json::{json, Value};
use tracing::{error, info};
use uuid::Uuid;

pub async fn queue_handler(event: Value, _context: Context) -> Result<Value, Error> {
    info!("Processing queue request");
    
    let config = MatchmakingConfig::load().map_err(|e| {
        error!("Failed to load config: {}", e);
        Error::from(e.to_string())
    })?;

    let matchmaker = LatencyMatchmaker::new(config).map_err(|e| {
        error!("Failed to create matchmaker: {}", e);
        Error::from(e.to_string())
    })?;

    let request: MatchmakingRequest = serde_json::from_value(event).map_err(|e| {
        error!("Failed to parse request: {}", e);
        Error::from(e.to_string())
    })?;

    let mut player = Player::new(request.player_id, request.preferred_region);
    player.ping_results = request.ping_results;

    match matchmaker.queue_player(player).await {
        Ok(response) => {
            info!("Queue request processed successfully");
            Ok(serde_json::to_value(response)?)
        }
        Err(e) => {
            error!("Failed to queue player: {}", e);
            Err(Error::from(e.to_string()))
        }
    }
}

pub async fn status_handler(event: Value, _context: Context) -> Result<Value, Error> {
    info!("Processing status request");
    
    let config = MatchmakingConfig::load().map_err(|e| {
        error!("Failed to load config: {}", e);
        Error::from(e.to_string())
    })?;

    let matchmaker = LatencyMatchmaker::new(config).map_err(|e| {
        error!("Failed to create matchmaker: {}", e);
        Error::from(e.to_string())
    })?;

    let player_id: Uuid = serde_json::from_value(event["player_id"].clone()).map_err(|e| {
        error!("Failed to parse player_id: {}", e);
        Error::from(e.to_string())
    })?;

    match matchmaker.check_match_status(player_id).await {
        Ok(response) => {
            info!("Status request processed successfully");
            Ok(serde_json::to_value(response)?)
        }
        Err(e) => {
            error!("Failed to check status: {}", e);
            Err(Error::from(e.to_string()))
        }
    }
}

pub async fn health_handler(_event: Value, _context: Context) -> Result<Value, Error> {
    info!("Health check requested");
    
    Ok(json!({
        "status": "healthy",
        "timestamp": std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
        "service": "fps-matchmaking"
    }))
}

pub async fn regions_handler(_event: Value, _context: Context) -> Result<Value, Error> {
    info!("Regions list requested");
    
    let config = MatchmakingConfig::load().map_err(|e| {
        error!("Failed to load config: {}", e);
        Error::from(e.to_string())
    })?;

    Ok(json!({
        "regions": config.matchmaking.regions,
        "max_ping_ms": config.matchmaking.max_ping_ms,
        "lobby_size": config.matchmaking.lobby_size
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::PingResult;
    use serde_json::json;

    #[tokio::test]
    async fn test_health_handler() {
        let event = json!({});
        let context = Context::default();
        
        let result = health_handler(event, context).await;
        assert!(result.is_ok());
        
        let response = result.unwrap();
        assert_eq!(response["status"], "healthy");
        assert_eq!(response["service"], "fps-matchmaking");
    }

    #[tokio::test]
    async fn test_regions_handler() {
        let event = json!({});
        let context = Context::default();
        
        let result = regions_handler(event, context).await;
        assert!(result.is_ok());
        
        let response = result.unwrap();
        assert!(response["regions"].is_array());
        assert!(response["max_ping_ms"].is_number());
    }

    #[test]
    fn test_request_parsing() {
        let event = json!({
            "player_id": "550e8400-e29b-41d4-a716-446655440000",
            "preferred_region": "us-east-1",
            "ping_results": [
                {
                    "region": "us-east-1",
                    "latency_ms": 30,
                    "server_endpoint": "test:7777"
                }
            ]
        });

        let request: Result<MatchmakingRequest, _> = serde_json::from_value(event);
        assert!(request.is_ok());
        
        let req = request.unwrap();
        assert_eq!(req.preferred_region, "us-east-1");
        assert_eq!(req.ping_results.len(), 1);
    }
}