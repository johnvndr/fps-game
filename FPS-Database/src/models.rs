use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerProfile {
    pub player_id: Uuid,
    pub username: String,
    pub email: String,
    pub level: u32,
    pub xp: u64,
    pub created_at: DateTime<Utc>,
    pub last_login: DateTime<Utc>,
    pub region: String,
    pub settings: PlayerSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerSettings {
    pub sensitivity: f32,
    pub fov: u32,
    pub crosshair_color: String,
    pub audio_volume: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponLoadout {
    pub loadout_id: Uuid,
    pub player_id: Uuid,
    pub name: String,
    pub primary_weapon: Weapon,
    pub secondary_weapon: Weapon,
    pub equipment: Vec<Equipment>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Weapon {
    pub weapon_id: String,
    pub name: String,
    pub attachments: Vec<Attachment>,
    pub skin: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub attachment_id: String,
    pub name: String,
    pub slot: AttachmentSlot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AttachmentSlot {
    Optic,
    Barrel,
    Stock,
    Underbarrel,
    Ammunition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Equipment {
    pub equipment_id: String,
    pub name: String,
    pub quantity: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchHistory {
    pub match_id: Uuid,
    pub player_id: Uuid,
    pub game_mode: String,
    pub map: String,
    pub result: MatchResult,
    pub stats: MatchStats,
    pub duration_seconds: u32,
    pub started_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MatchResult {
    Win,
    Loss,
    Draw,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchStats {
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub damage_dealt: u32,
    pub damage_taken: u32,
    pub headshots: u32,
    pub accuracy_percentage: f32,
    pub distance_traveled: f32,
    pub xp_earned: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerStats {
    pub player_id: Uuid,
    pub total_kills: u64,
    pub total_deaths: u64,
    pub total_assists: u64,
    pub total_matches: u64,
    pub wins: u64,
    pub losses: u64,
    pub total_damage: u64,
    pub total_headshots: u64,
    pub total_playtime_seconds: u64,
    pub highest_killstreak: u32,
    pub favorite_weapon: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Leaderboard {
    pub leaderboard_type: LeaderboardType,
    pub season: String,
    pub entries: Vec<LeaderboardEntry>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LeaderboardType {
    Kills,
    KillDeathRatio,
    Wins,
    Level,
    Headshots,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardEntry {
    pub rank: u32,
    pub player_id: Uuid,
    pub username: String,
    pub value: f64,
    pub level: u32,
}

// DynamoDB Item structure for single-table design
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamoItem {
    pub pk: String,      // Partition Key
    pub sk: String,      // Sort Key
    pub gsi1pk: Option<String>, // GSI1 Partition Key
    pub gsi1sk: Option<String>, // GSI1 Sort Key
    pub ttl: Option<u64>, // TTL for automatic deletion
    pub data: serde_json::Value, // Actual data
}

impl PlayerProfile {
    pub fn new(username: String, email: String, region: String) -> Self {
        Self {
            player_id: Uuid::new_v4(),
            username,
            email,
            level: 1,
            xp: 0,
            created_at: Utc::now(),
            last_login: Utc::now(),
            region,
            settings: PlayerSettings::default(),
        }
    }

    pub fn to_dynamo_item(&self) -> DynamoItem {
        DynamoItem {
            pk: format!("USER#{}", self.player_id),
            sk: "PROFILE".to_string(),
            gsi1pk: Some(format!("REGION#{}", self.region)),
            gsi1sk: Some(format!("LEVEL#{:010}", self.level)),
            ttl: None, // Player profiles don't expire
            data: serde_json::to_value(self).unwrap(),
        }
    }
}

impl PlayerSettings {
    pub fn default() -> Self {
        Self {
            sensitivity: 1.0,
            fov: 90,
            crosshair_color: "#FFFFFF".to_string(),
            audio_volume: 0.8,
        }
    }
}

impl MatchHistory {
    pub fn to_dynamo_item(&self, ttl_days: u32) -> DynamoItem {
        let ttl = self.ended_at.timestamp() as u64 + (ttl_days as u64 * 24 * 60 * 60);
        
        DynamoItem {
            pk: format!("USER#{}", self.player_id),
            sk: format!("MATCH#{}", self.started_at.timestamp()),
            gsi1pk: Some(format!("MATCH#{}", self.match_id)),
            gsi1sk: Some(format!("PLAYER#{}", self.player_id)),
            ttl: Some(ttl),
            data: serde_json::to_value(self).unwrap(),
        }
    }
}

impl PlayerStats {
    pub fn kd_ratio(&self) -> f64 {
        if self.total_deaths == 0 {
            self.total_kills as f64
        } else {
            self.total_kills as f64 / self.total_deaths as f64
        }
    }

    pub fn win_rate(&self) -> f64 {
        if self.total_matches == 0 {
            0.0
        } else {
            self.wins as f64 / self.total_matches as f64
        }
    }

    pub fn to_dynamo_item(&self) -> DynamoItem {
        DynamoItem {
            pk: format!("USER#{}", self.player_id),
            sk: "STATS".to_string(),
            gsi1pk: Some("LEADERBOARD#KD".to_string()),
            gsi1sk: Some(format!("{:010.3}", self.kd_ratio())),
            ttl: None,
            data: serde_json::to_value(self).unwrap(),
        }
    }
}