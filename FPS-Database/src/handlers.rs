use crate::config::DatabaseConfig;
use crate::database::GameDatabase;
use crate::models::{MatchHistory, PlayerProfile, PlayerStats, WeaponLoadout};
use lambda_runtime::{Context, Error};
use serde_json::{json, Value};
use tracing::{error, info};
use uuid::Uuid;

pub async fn create_player_handler(event: Value, _context: Context) -> Result<Value, Error> {
    info!("Processing create player request");
    
    let config = DatabaseConfig::load().map_err(|e| Error::from(e.to_string()))?;
    let db = GameDatabase::new(config).await.map_err(|e| Error::from(e.to_string()))?;

    let profile: PlayerProfile = serde_json::from_value(event).map_err(|e| {
        error!("Failed to parse player profile: {}", e);
        Error::from(e.to_string())
    })?;

    match db.create_player(profile.clone()).await {
        Ok(_) => {
            info!("Player created successfully: {}", profile.player_id);
            Ok(json!({
                "status": "success",
                "player_id": profile.player_id,
                "message": "Player created successfully"
            }))
        }
        Err(e) => {
            error!("Failed to create player: {}", e);
            Err(Error::from(e.to_string()))
        }
    }
}

pub async fn get_player_handler(event: Value, _context: Context) -> Result<Value, Error> {
    info!("Processing get player request");
    
    let config = DatabaseConfig::load().map_err(|e| Error::from(e.to_string()))?;
    let db = GameDatabase::new(config).await.map_err(|e| Error::from(e.to_string()))?;

    let player_id: Uuid = serde_json::from_value(event["player_id"].clone()).map_err(|e| {
        error!("Failed to parse player_id: {}", e);
        Error::from(e.to_string())
    })?;

    match db.get_player(player_id).await {
        Ok(Some(profile)) => {
            info!("Player retrieved successfully: {}", player_id);
            Ok(serde_json::to_value(profile)?)
        }
        Ok(None) => {
            info!("Player not found: {}", player_id);
            Ok(json!({
                "status": "not_found",
                "message": "Player not found"
            }))
        }
        Err(e) => {
            error!("Failed to get player: {}", e);
            Err(Error::from(e.to_string()))
        }
    }
}

pub async fn save_match_handler(event: Value, _context: Context) -> Result<Value, Error> {
    info!("Processing save match request");
    
    let config = DatabaseConfig::load().map_err(|e| Error::from(e.to_string()))?;
    let db = GameDatabase::new(config).await.map_err(|e| Error::from(e.to_string()))?;

    let match_history: MatchHistory = serde_json::from_value(event).map_err(|e| {
        error!("Failed to parse match history: {}", e);
        Error::from(e.to_string())
    })?;

    match db.save_match(match_history.clone()).await {
        Ok(_) => {
            info!("Match saved successfully: {}", match_history.match_id);
            Ok(json!({
                "status": "success",
                "match_id": match_history.match_id,
                "message": "Match saved successfully"
            }))
        }
        Err(e) => {
            error!("Failed to save match: {}", e);
            Err(Error::from(e.to_string()))
        }
    }
}

pub async fn get_player_stats_handler(event: Value, _context: Context) -> Result<Value, Error> {
    info!("Processing get player stats request");
    
    let config = DatabaseConfig::load().map_err(|e| Error::from(e.to_string()))?;
    let db = GameDatabase::new(config).await.map_err(|e| Error::from(e.to_string()))?;

    let player_id: Uuid = serde_json::from_value(event["player_id"].clone()).map_err(|e| {
        error!("Failed to parse player_id: {}", e);
        Error::from(e.to_string())
    })?;

    match db.get_player_stats(player_id).await {
        Ok(Some(stats)) => {
            info!("Player stats retrieved successfully: {}", player_id);
            Ok(serde_json::to_value(stats)?)
        }
        Ok(None) => {
            info!("Player stats not found: {}", player_id);
            Ok(json!({
                "status": "not_found",
                "message": "Player stats not found"
            }))
        }
        Err(e) => {
            error!("Failed to get player stats: {}", e);
            Err(Error::from(e.to_string()))
        }
    }
}

pub async fn update_player_stats_handler(event: Value, _context: Context) -> Result<Value, Error> {
    info!("Processing update player stats request");
    
    let config = DatabaseConfig::load().map_err(|e| Error::from(e.to_string()))?;
    let db = GameDatabase::new(config).await.map_err(|e| Error::from(e.to_string()))?;

    let stats: PlayerStats = serde_json::from_value(event).map_err(|e| {
        error!("Failed to parse player stats: {}", e);
        Error::from(e.to_string())
    })?;

    match db.update_player_stats(stats.clone()).await {
        Ok(_) => {
            info!("Player stats updated successfully: {}", stats.player_id);
            Ok(json!({
                "status": "success",
                "player_id": stats.player_id,
                "message": "Player stats updated successfully"
            }))
        }
        Err(e) => {
            error!("Failed to update player stats: {}", e);
            Err(Error::from(e.to_string()))
        }
    }
}

pub async fn get_leaderboard_handler(event: Value, _context: Context) -> Result<Value, Error> {
    info!("Processing get leaderboard request");
    
    let config = DatabaseConfig::load().map_err(|e| Error::from(e.to_string()))?;
    let db = GameDatabase::new(config).await.map_err(|e| Error::from(e.to_string()))?;

    let limit: i32 = event["limit"].as_i64().unwrap_or(100) as i32;

    match db.get_top_players_by_kd(limit).await {
        Ok(players) => {
            info!("Leaderboard retrieved successfully with {} players", players.len());
            Ok(json!({
                "status": "success",
                "players": players,
                "count": players.len()
            }))
        }
        Err(e) => {
            error!("Failed to get leaderboard: {}", e);
            Err(Error::from(e.to_string()))
        }
    }
}

pub async fn save_loadout_handler(event: Value, _context: Context) -> Result<Value, Error> {
    info!("Processing save loadout request");
    
    let config = DatabaseConfig::load().map_err(|e| Error::from(e.to_string()))?;
    let db = GameDatabase::new(config).await.map_err(|e| Error::from(e.to_string()))?;

    let loadout: WeaponLoadout = serde_json::from_value(event).map_err(|e| {
        error!("Failed to parse weapon loadout: {}", e);
        Error::from(e.to_string())
    })?;

    match db.save_loadout(loadout.clone()).await {
        Ok(_) => {
            info!("Loadout saved successfully: {}", loadout.loadout_id);
            Ok(json!({
                "status": "success",
                "loadout_id": loadout.loadout_id,
                "message": "Loadout saved successfully"
            }))
        }
        Err(e) => {
            error!("Failed to save loadout: {}", e);
            Err(Error::from(e.to_string()))
        }
    }
}

pub async fn get_player_loadouts_handler(event: Value, _context: Context) -> Result<Value, Error> {
    info!("Processing get player loadouts request");
    
    let config = DatabaseConfig::load().map_err(|e| Error::from(e.to_string()))?;
    let db = GameDatabase::new(config).await.map_err(|e| Error::from(e.to_string()))?;

    let player_id: Uuid = serde_json::from_value(event["player_id"].clone()).map_err(|e| {
        error!("Failed to parse player_id: {}", e);
        Error::from(e.to_string())
    })?;

    match db.get_player_loadouts(player_id).await {
        Ok(loadouts) => {
            info!("Player loadouts retrieved successfully: {} loadouts", loadouts.len());
            Ok(json!({
                "status": "success",
                "loadouts": loadouts,
                "count": loadouts.len()
            }))
        }
        Err(e) => {
            error!("Failed to get player loadouts: {}", e);
            Err(Error::from(e.to_string()))
        }
    }
}

pub async fn get_match_history_handler(event: Value, _context: Context) -> Result<Value, Error> {
    info!("Processing get match history request");
    
    let config = DatabaseConfig::load().map_err(|e| Error::from(e.to_string()))?;
    let db = GameDatabase::new(config).await.map_err(|e| Error::from(e.to_string()))?;

    let player_id: Uuid = serde_json::from_value(event["player_id"].clone()).map_err(|e| {
        error!("Failed to parse player_id: {}", e);
        Error::from(e.to_string())
    })?;

    let limit: Option<i32> = event["limit"].as_i64().map(|l| l as i32);

    match db.get_player_matches(player_id, limit).await {
        Ok(matches) => {
            info!("Match history retrieved successfully: {} matches", matches.len());
            Ok(json!({
                "status": "success",
                "matches": matches,
                "count": matches.len()
            }))
        }
        Err(e) => {
            error!("Failed to get match history: {}", e);
            Err(Error::from(e.to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[tokio::test]
    async fn test_player_id_parsing() {
        let event = json!({
            "player_id": "550e8400-e29b-41d4-a716-446655440000"
        });

        let player_id: Result<Uuid, _> = serde_json::from_value(event["player_id"].clone());
        assert!(player_id.is_ok());
    }

    #[test]
    fn test_limit_parsing() {
        let event = json!({
            "limit": 50
        });

        let limit: i32 = event["limit"].as_i64().unwrap_or(100) as i32;
        assert_eq!(limit, 50);
    }

    #[test]
    fn test_default_limit() {
        let event = json!({});
        let limit: i32 = event["limit"].as_i64().unwrap_or(100) as i32;
        assert_eq!(limit, 100);
    }
}