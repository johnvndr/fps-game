use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchmakingConfig {
    pub matchmaking: MatchmakingSettings,
    pub aws: AwsConfig,
    pub redis: RedisConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchmakingSettings {
    pub max_ping_ms: u32,
    pub lobby_size: u32,
    pub queue_timeout_seconds: u32,
    pub ping_test_timeout_ms: u32,
    pub min_players_to_start: u32,
    pub regions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AwsConfig {
    pub dynamodb_table: String,
    pub region: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisConfig {
    pub url: String,
    pub connection_timeout_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
}

impl Default for MatchmakingConfig {
    fn default() -> Self {
        Self {
            matchmaking: MatchmakingSettings {
                max_ping_ms: 50,
                lobby_size: 12,
                queue_timeout_seconds: 120,
                ping_test_timeout_ms: 5000,
                min_players_to_start: 8,
                regions: vec![
                    "us-east-1".to_string(),
                    "us-west-2".to_string(),
                    "eu-west-1".to_string(),
                    "ap-southeast-1".to_string(),
                ],
            },
            aws: AwsConfig {
                dynamodb_table: "fps-matchmaking".to_string(),
                region: "us-east-1".to_string(),
            },
            redis: RedisConfig {
                url: "redis://localhost:6379".to_string(),
                connection_timeout_ms: 5000,
            },
            logging: LoggingConfig {
                level: "info".to_string(),
            },
        }
    }
}

impl MatchmakingConfig {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let mut config = Self::default();

        // Load from JSON file if exists
        if let Ok(json_str) = std::fs::read_to_string("matchmaking-config.json") {
            config = serde_json::from_str(&json_str)?;
        }

        // Override with environment variables
        if let Ok(max_ping) = env::var("MM_MAX_PING_MS") {
            config.matchmaking.max_ping_ms = max_ping.parse()?;
        }
        if let Ok(lobby_size) = env::var("MM_LOBBY_SIZE") {
            config.matchmaking.lobby_size = lobby_size.parse()?;
        }
        if let Ok(queue_timeout) = env::var("MM_QUEUE_TIMEOUT_SECONDS") {
            config.matchmaking.queue_timeout_seconds = queue_timeout.parse()?;
        }
        if let Ok(min_players) = env::var("MM_MIN_PLAYERS_TO_START") {
            config.matchmaking.min_players_to_start = min_players.parse()?;
        }
        if let Ok(table) = env::var("MM_DYNAMODB_TABLE") {
            config.aws.dynamodb_table = table;
        }
        if let Ok(region) = env::var("MM_AWS_REGION") {
            config.aws.region = region;
        }
        if let Ok(redis_url) = env::var("MM_REDIS_URL") {
            config.redis.url = redis_url;
        }
        if let Ok(log_level) = env::var("MM_LOG_LEVEL") {
            config.logging.level = log_level;
        }

        Ok(config)
    }
}