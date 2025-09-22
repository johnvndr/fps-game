use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameConfig {
    pub server: ServerConfig,
    pub movement: MovementConfig,
    pub network: NetworkConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub tick_rate: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovementConfig {
    pub walk_speed: f32,
    pub sprint_speed: f32,
    pub crouch_speed: f32,
    pub prone_speed: f32,
    pub jump_velocity: f32,
    pub gravity: f32,
    pub sprint_duration_ms: u64,
    pub crouch_duration_ms: u64,
    pub prone_duration_ms: u64,
    pub jump_cooldown_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub max_packet_size: usize,
    pub lag_compensation_ms: u64,
    pub client_timeout_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            server: ServerConfig {
                host: "0.0.0.0".to_string(),
                port: 7777,
                tick_rate: 60,
            },
            movement: MovementConfig {
                walk_speed: 4.5,
                sprint_speed: 6.8,
                crouch_speed: 2.2,
                prone_speed: 1.1,
                jump_velocity: 8.0,
                gravity: 9.81,
                sprint_duration_ms: 5000,
                crouch_duration_ms: 0,
                prone_duration_ms: 1000,
                jump_cooldown_ms: 500,
            },
            network: NetworkConfig {
                max_packet_size: 1400,
                lag_compensation_ms: 1000,
                client_timeout_ms: 10000,
            },
            logging: LoggingConfig {
                level: "info".to_string(),
            },
        }
    }
}

impl GameConfig {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let mut config = Self::default();

        // Load from JSON file if exists
        if let Ok(json_str) = std::fs::read_to_string("config.json") {
            config = serde_json::from_str(&json_str)?;
        }

        // Override with environment variables
        if let Ok(host) = env::var("FPS_SERVER_HOST") {
            config.server.host = host;
        }
        if let Ok(port) = env::var("FPS_SERVER_PORT") {
            config.server.port = port.parse()?;
        }
        if let Ok(tick_rate) = env::var("FPS_TICK_RATE") {
            config.server.tick_rate = tick_rate.parse()?;
        }
        if let Ok(log_level) = env::var("FPS_LOG_LEVEL") {
            config.logging.level = log_level;
        }
        if let Ok(walk_speed) = env::var("FPS_WALK_SPEED") {
            config.movement.walk_speed = walk_speed.parse()?;
        }
        if let Ok(sprint_speed) = env::var("FPS_SPRINT_SPEED") {
            config.movement.sprint_speed = sprint_speed.parse()?;
        }
        if let Ok(crouch_speed) = env::var("FPS_CROUCH_SPEED") {
            config.movement.crouch_speed = crouch_speed.parse()?;
        }
        if let Ok(prone_speed) = env::var("FPS_PRONE_SPEED") {
            config.movement.prone_speed = prone_speed.parse()?;
        }
        if let Ok(jump_velocity) = env::var("FPS_JUMP_VELOCITY") {
            config.movement.jump_velocity = jump_velocity.parse()?;
        }
        if let Ok(sprint_duration) = env::var("FPS_SPRINT_DURATION_MS") {
            config.movement.sprint_duration_ms = sprint_duration.parse()?;
        }
        if let Ok(crouch_duration) = env::var("FPS_CROUCH_DURATION_MS") {
            config.movement.crouch_duration_ms = crouch_duration.parse()?;
        }
        if let Ok(prone_duration) = env::var("FPS_PRONE_DURATION_MS") {
            config.movement.prone_duration_ms = prone_duration.parse()?;
        }
        if let Ok(jump_cooldown) = env::var("FPS_JUMP_COOLDOWN_MS") {
            config.movement.jump_cooldown_ms = jump_cooldown.parse()?;
        }

        Ok(config)
    }

    pub fn server_address(&self) -> String {
        format!("{}:{}", self.server.host, self.server.port)
    }
}