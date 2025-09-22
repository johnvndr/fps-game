use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub id: Uuid,
    pub region: String,
    pub ping_results: Vec<PingResult>,
    pub queue_timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingResult {
    pub region: String,
    pub latency_ms: u32,
    pub server_endpoint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchmakingRequest {
    pub player_id: Uuid,
    pub preferred_region: String,
    pub ping_results: Vec<PingResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchmakingResponse {
    pub status: MatchStatus,
    pub match_id: Option<Uuid>,
    pub server_endpoint: Option<String>,
    pub players: Option<Vec<Uuid>>,
    pub estimated_wait_time_seconds: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MatchStatus {
    Queued,
    MatchFound,
    Timeout,
    Error(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameMatch {
    pub id: Uuid,
    pub region: String,
    pub server_endpoint: String,
    pub players: Vec<Uuid>,
    pub created_at: u64,
    pub status: GameMatchStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GameMatchStatus {
    Forming,
    Ready,
    InProgress,
    Completed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInfo {
    pub region: String,
    pub endpoint: String,
    pub current_players: u32,
    pub max_players: u32,
    pub average_ping_ms: u32,
    pub status: ServerStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ServerStatus {
    Available,
    Full,
    Maintenance,
}

impl Player {
    pub fn new(id: Uuid, region: String) -> Self {
        Self {
            id,
            region,
            ping_results: Vec::new(),
            queue_timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }

    pub fn best_ping_result(&self) -> Option<&PingResult> {
        self.ping_results.iter().min_by_key(|p| p.latency_ms)
    }
}

impl GameMatch {
    pub fn new(region: String, server_endpoint: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            region,
            server_endpoint,
            players: Vec::new(),
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            status: GameMatchStatus::Forming,
        }
    }

    pub fn add_player(&mut self, player_id: Uuid) -> bool {
        if self.players.len() < 12 && !self.players.contains(&player_id) {
            self.players.push(player_id);
            true
        } else {
            false
        }
    }

    pub fn is_ready(&self, min_players: u32) -> bool {
        self.players.len() >= min_players as usize
    }
}