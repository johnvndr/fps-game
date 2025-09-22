use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub aws: AwsConfig,
    pub tables: TableConfig,
    pub logging: LoggingConfig,
    pub cache: CacheConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AwsConfig {
    pub region: String,
    pub table_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableConfig {
    pub ttl_days: u32,
    pub batch_size: usize,
    pub max_retries: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    pub player_cache_ttl_seconds: u64,
    pub stats_cache_ttl_seconds: u64,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            aws: AwsConfig {
                region: "us-east-1".to_string(),
                table_name: "fps-game-data".to_string(),
            },
            tables: TableConfig {
                ttl_days: 90,
                batch_size: 25,
                max_retries: 3,
            },
            logging: LoggingConfig {
                level: "info".to_string(),
            },
            cache: CacheConfig {
                player_cache_ttl_seconds: 300,
                stats_cache_ttl_seconds: 60,
            },
        }
    }
}

impl DatabaseConfig {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let mut config = Self::default();

        // Load from JSON file if exists
        if let Ok(json_str) = std::fs::read_to_string("database-config.json") {
            config = serde_json::from_str(&json_str)?;
        }

        // Override with environment variables
        if let Ok(region) = env::var("DB_AWS_REGION") {
            config.aws.region = region;
        }
        if let Ok(table_name) = env::var("DB_TABLE_NAME") {
            config.aws.table_name = table_name;
        }
        if let Ok(ttl_days) = env::var("DB_TTL_DAYS") {
            config.tables.ttl_days = ttl_days.parse()?;
        }
        if let Ok(batch_size) = env::var("DB_BATCH_SIZE") {
            config.tables.batch_size = batch_size.parse()?;
        }
        if let Ok(log_level) = env::var("DB_LOG_LEVEL") {
            config.logging.level = log_level;
        }
        if let Ok(player_cache_ttl) = env::var("DB_PLAYER_CACHE_TTL") {
            config.cache.player_cache_ttl_seconds = player_cache_ttl.parse()?;
        }

        Ok(config)
    }
}