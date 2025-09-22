use crate::config::MatchmakingConfig;
use crate::models::{GameMatch, GameMatchStatus, MatchStatus, MatchmakingResponse, Player, ServerInfo, ServerStatus};
use redis::AsyncCommands;
use std::collections::HashMap;
use tracing::{debug, info, warn};
use uuid::Uuid;

pub struct LatencyMatchmaker {
    config: MatchmakingConfig,
    redis_client: redis::Client,
}

impl LatencyMatchmaker {
    pub fn new(config: MatchmakingConfig) -> Result<Self, Box<dyn std::error::Error>> {
        let redis_client = redis::Client::open(config.redis.url.as_str())?;
        
        Ok(Self {
            config,
            redis_client,
        })
    }

    pub async fn queue_player(&self, player: Player) -> Result<MatchmakingResponse, Box<dyn std::error::Error>> {
        let mut conn = self.redis_client.get_async_connection().await?;
        
        // Find best region for player based on ping
        let best_region = self.find_best_region(&player)?;
        info!("Player {} queued for region {}", player.id, best_region);

        // Add player to region queue
        let queue_key = format!("queue:{}", best_region);
        let player_data = serde_json::to_string(&player)?;
        conn.lpush(&queue_key, &player_data).await?;

        // Try to form a match immediately
        if let Some(game_match) = self.try_form_match(&best_region).await? {
            info!("Match {} formed immediately for region {}", game_match.id, best_region);
            
            // Remove players from queue
            self.remove_players_from_queue(&best_region, &game_match.players).await?;
            
            // Store match
            let match_key = format!("match:{}", game_match.id);
            let match_data = serde_json::to_string(&game_match)?;
            conn.set(&match_key, &match_data).await?;
            conn.expire(&match_key, 3600).await?; // 1 hour TTL

            return Ok(MatchmakingResponse {
                status: MatchStatus::MatchFound,
                match_id: Some(game_match.id),
                server_endpoint: Some(game_match.server_endpoint),
                players: Some(game_match.players),
                estimated_wait_time_seconds: None,
            });
        }

        // Estimate wait time
        let queue_size: i32 = conn.llen(&queue_key).await?;
        let estimated_wait = self.estimate_wait_time(queue_size as u32);

        Ok(MatchmakingResponse {
            status: MatchStatus::Queued,
            match_id: None,
            server_endpoint: None,
            players: None,
            estimated_wait_time_seconds: Some(estimated_wait),
        })
    }

    pub async fn check_match_status(&self, player_id: Uuid) -> Result<MatchmakingResponse, Box<dyn std::error::Error>> {
        let mut conn = self.redis_client.get_async_connection().await?;
        
        // Check if player is in any active match
        let pattern = "match:*";
        let keys: Vec<String> = conn.keys(pattern).await?;
        
        for key in keys {
            let match_data: String = conn.get(&key).await?;
            if let Ok(game_match) = serde_json::from_str::<GameMatch>(&match_data) {
                if game_match.players.contains(&player_id) {
                    return Ok(MatchmakingResponse {
                        status: MatchStatus::MatchFound,
                        match_id: Some(game_match.id),
                        server_endpoint: Some(game_match.server_endpoint),
                        players: Some(game_match.players),
                        estimated_wait_time_seconds: None,
                    });
                }
            }
        }

        // Check queue position
        for region in &self.config.matchmaking.regions {
            let queue_key = format!("queue:{}", region);
            let queue: Vec<String> = conn.lrange(&queue_key, 0, -1).await?;
            
            for (index, player_data) in queue.iter().enumerate() {
                if let Ok(player) = serde_json::from_str::<Player>(player_data) {
                    if player.id == player_id {
                        let estimated_wait = self.estimate_wait_time(index as u32);
                        return Ok(MatchmakingResponse {
                            status: MatchStatus::Queued,
                            match_id: None,
                            server_endpoint: None,
                            players: None,
                            estimated_wait_time_seconds: Some(estimated_wait),
                        });
                    }
                }
            }
        }

        Ok(MatchmakingResponse {
            status: MatchStatus::Error("Player not found in queue".to_string()),
            match_id: None,
            server_endpoint: None,
            players: None,
            estimated_wait_time_seconds: None,
        })
    }

    async fn try_form_match(&self, region: &str) -> Result<Option<GameMatch>, Box<dyn std::error::Error>> {
        let mut conn = self.redis_client.get_async_connection().await?;
        let queue_key = format!("queue:{}", region);
        
        let queue_size: i32 = conn.llen(&queue_key).await?;
        if queue_size < self.config.matchmaking.min_players_to_start as i32 {
            return Ok(None);
        }

        // Get available server for region
        let server_endpoint = self.get_available_server(region).await?;
        if server_endpoint.is_none() {
            warn!("No available servers for region {}", region);
            return Ok(None);
        }

        // Create match and add players
        let mut game_match = GameMatch::new(region.to_string(), server_endpoint.unwrap());
        
        let players_to_take = std::cmp::min(queue_size as u32, self.config.matchmaking.lobby_size);
        for _ in 0..players_to_take {
            if let Ok(Some(player_data)) = conn.rpop::<_, Option<String>>(&queue_key, None).await {
                if let Ok(player) = serde_json::from_str::<Player>(&player_data) {
                    game_match.add_player(player.id);
                }
            }
        }

        if game_match.is_ready(self.config.matchmaking.min_players_to_start) {
            game_match.status = GameMatchStatus::Ready;
            Ok(Some(game_match))
        } else {
            // Put players back in queue if not enough
            for player_id in &game_match.players {
                let player = Player::new(*player_id, region.to_string());
                let player_data = serde_json::to_string(&player)?;
                conn.rpush(&queue_key, &player_data).await?;
            }
            Ok(None)
        }
    }

    fn find_best_region(&self, player: &Player) -> Result<String, Box<dyn std::error::Error>> {
        if let Some(best_ping) = player.best_ping_result() {
            if best_ping.latency_ms <= self.config.matchmaking.max_ping_ms {
                return Ok(best_ping.region.clone());
            }
        }
        
        // Fallback to preferred region
        Ok(player.region.clone())
    }

    async fn get_available_server(&self, region: &str) -> Result<Option<String>, Box<dyn std::error::Error>> {
        // Mock server selection - in production, query actual server status
        let servers = HashMap::from([
            ("us-east-1", "game-server-use1.example.com:7777"),
            ("us-west-2", "game-server-usw2.example.com:7777"),
            ("eu-west-1", "game-server-euw1.example.com:7777"),
            ("ap-southeast-1", "game-server-apse1.example.com:7777"),
        ]);

        Ok(servers.get(region).map(|s| s.to_string()))
    }

    async fn remove_players_from_queue(&self, region: &str, players: &[Uuid]) -> Result<(), Box<dyn std::error::Error>> {
        let mut conn = self.redis_client.get_async_connection().await?;
        let queue_key = format!("queue:{}", region);
        
        for player_id in players {
            // Remove player from queue (simplified - in production use more efficient method)
            let queue: Vec<String> = conn.lrange(&queue_key, 0, -1).await?;
            for player_data in queue {
                if let Ok(player) = serde_json::from_str::<Player>(&player_data) {
                    if player.id == *player_id {
                        conn.lrem(&queue_key, 1, &player_data).await?;
                        break;
                    }
                }
            }
        }
        
        Ok(())
    }

    fn estimate_wait_time(&self, queue_position: u32) -> u32 {
        // Simple estimation: assume 1 match every 30 seconds
        let matches_ahead = queue_position / self.config.matchmaking.min_players_to_start;
        matches_ahead * 30
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::PingResult;

    #[tokio::test]
    async fn test_find_best_region() {
        let config = MatchmakingConfig::default();
        let matchmaker = LatencyMatchmaker::new(config).unwrap();
        
        let mut player = Player::new(Uuid::new_v4(), "us-east-1".to_string());
        player.ping_results = vec![
            PingResult {
                region: "us-east-1".to_string(),
                latency_ms: 30,
                server_endpoint: "test1".to_string(),
            },
            PingResult {
                region: "us-west-2".to_string(),
                latency_ms: 80,
                server_endpoint: "test2".to_string(),
            },
        ];

        let best_region = matchmaker.find_best_region(&player).unwrap();
        assert_eq!(best_region, "us-east-1");
    }

    #[test]
    fn test_match_creation() {
        let mut game_match = GameMatch::new("us-east-1".to_string(), "test:7777".to_string());
        let player_id = Uuid::new_v4();
        
        assert!(game_match.add_player(player_id));
        assert_eq!(game_match.players.len(), 1);
        assert!(!game_match.is_ready(8));
    }

    #[test]
    fn test_wait_time_estimation() {
        let config = MatchmakingConfig::default();
        let matchmaker = LatencyMatchmaker::new(config).unwrap();
        
        let wait_time = matchmaker.estimate_wait_time(16);
        assert_eq!(wait_time, 60); // 2 matches ahead * 30 seconds
    }
}