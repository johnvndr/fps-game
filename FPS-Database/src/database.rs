use crate::config::DatabaseConfig;
use crate::models::{DynamoItem, MatchHistory, PlayerProfile, PlayerStats, WeaponLoadout};
use aws_sdk_dynamodb::{Client, Error as DynamoError};
use aws_sdk_dynamodb::types::{AttributeValue, WriteRequest, PutRequest};
use serde_json::Value;
use std::collections::HashMap;
use tracing::{debug, error, info, warn};
use uuid::Uuid;

pub struct GameDatabase {
    client: Client,
    config: DatabaseConfig,
}

impl GameDatabase {
    pub async fn new(config: DatabaseConfig) -> Result<Self, Box<dyn std::error::Error>> {
        let aws_config = aws_config::from_env()
            .region(config.aws.region.clone())
            .load()
            .await;
        
        let client = Client::new(&aws_config);
        
        Ok(Self { client, config })
    }

    // Player Profile Operations
    pub async fn create_player(&self, profile: PlayerProfile) -> Result<(), Box<dyn std::error::Error>> {
        let item = profile.to_dynamo_item();
        self.put_item(item).await?;
        info!("Created player profile: {}", profile.player_id);
        Ok(())
    }

    pub async fn get_player(&self, player_id: Uuid) -> Result<Option<PlayerProfile>, Box<dyn std::error::Error>> {
        let pk = format!("USER#{}", player_id);
        let sk = "PROFILE".to_string();
        
        match self.get_item(&pk, &sk).await? {
            Some(item) => {
                let profile: PlayerProfile = serde_json::from_value(item.data)?;
                Ok(Some(profile))
            }
            None => Ok(None),
        }
    }

    pub async fn update_player_level(&self, player_id: Uuid, level: u32, xp: u64) -> Result<(), Box<dyn std::error::Error>> {
        let pk = format!("USER#{}", player_id);
        let sk = "PROFILE".to_string();
        
        let update_expression = "SET #level = :level, #xp = :xp, #updated_at = :updated_at";
        let mut expression_attribute_names = HashMap::new();
        expression_attribute_names.insert("#level".to_string(), "level".to_string());
        expression_attribute_names.insert("#xp".to_string(), "xp".to_string());
        expression_attribute_names.insert("#updated_at".to_string(), "updated_at".to_string());
        
        let mut expression_attribute_values = HashMap::new();
        expression_attribute_values.insert(":level".to_string(), AttributeValue::N(level.to_string()));
        expression_attribute_values.insert(":xp".to_string(), AttributeValue::N(xp.to_string()));
        expression_attribute_values.insert(":updated_at".to_string(), 
            AttributeValue::S(chrono::Utc::now().to_rfc3339()));

        self.client
            .update_item()
            .table_name(&self.config.aws.table_name)
            .key("pk", AttributeValue::S(pk))
            .key("sk", AttributeValue::S(sk))
            .update_expression(update_expression)
            .set_expression_attribute_names(Some(expression_attribute_names))
            .set_expression_attribute_values(Some(expression_attribute_values))
            .send()
            .await?;

        debug!("Updated player level: {} to level {}", player_id, level);
        Ok(())
    }

    // Match History Operations
    pub async fn save_match(&self, match_history: MatchHistory) -> Result<(), Box<dyn std::error::Error>> {
        let item = match_history.to_dynamo_item(self.config.tables.ttl_days);
        self.put_item(item).await?;
        info!("Saved match history: {}", match_history.match_id);
        Ok(())
    }

    pub async fn get_player_matches(&self, player_id: Uuid, limit: Option<i32>) -> Result<Vec<MatchHistory>, Box<dyn std::error::Error>> {
        let pk = format!("USER#{}", player_id);
        
        let mut query = self.client
            .query()
            .table_name(&self.config.aws.table_name)
            .key_condition_expression("pk = :pk AND begins_with(sk, :sk_prefix)")
            .expression_attribute_values(":pk", AttributeValue::S(pk))
            .expression_attribute_values(":sk_prefix", AttributeValue::S("MATCH#".to_string()))
            .scan_index_forward(false); // Most recent first

        if let Some(limit) = limit {
            query = query.limit(limit);
        }

        let result = query.send().await?;
        let mut matches = Vec::new();

        if let Some(items) = result.items {
            for item in items {
                if let Some(data) = item.get("data") {
                    if let AttributeValue::S(json_str) = data {
                        let match_history: MatchHistory = serde_json::from_str(json_str)?;
                        matches.push(match_history);
                    }
                }
            }
        }

        debug!("Retrieved {} matches for player {}", matches.len(), player_id);
        Ok(matches)
    }

    // Player Stats Operations
    pub async fn update_player_stats(&self, stats: PlayerStats) -> Result<(), Box<dyn std::error::Error>> {
        let item = stats.to_dynamo_item();
        self.put_item(item).await?;
        debug!("Updated stats for player: {}", stats.player_id);
        Ok(())
    }

    pub async fn get_player_stats(&self, player_id: Uuid) -> Result<Option<PlayerStats>, Box<dyn std::error::Error>> {
        let pk = format!("USER#{}", player_id);
        let sk = "STATS".to_string();
        
        match self.get_item(&pk, &sk).await? {
            Some(item) => {
                let stats: PlayerStats = serde_json::from_value(item.data)?;
                Ok(Some(stats))
            }
            None => Ok(None),
        }
    }

    // Weapon Loadout Operations
    pub async fn save_loadout(&self, loadout: WeaponLoadout) -> Result<(), Box<dyn std::error::Error>> {
        let item = DynamoItem {
            pk: format!("USER#{}", loadout.player_id),
            sk: format!("LOADOUT#{}", loadout.loadout_id),
            gsi1pk: Some(format!("PLAYER#{}", loadout.player_id)),
            gsi1sk: Some(format!("ACTIVE#{}", loadout.is_active)),
            ttl: None,
            data: serde_json::to_value(&loadout)?,
        };
        
        self.put_item(item).await?;
        info!("Saved loadout: {} for player: {}", loadout.loadout_id, loadout.player_id);
        Ok(())
    }

    pub async fn get_player_loadouts(&self, player_id: Uuid) -> Result<Vec<WeaponLoadout>, Box<dyn std::error::Error>> {
        let pk = format!("USER#{}", player_id);
        
        let result = self.client
            .query()
            .table_name(&self.config.aws.table_name)
            .key_condition_expression("pk = :pk AND begins_with(sk, :sk_prefix)")
            .expression_attribute_values(":pk", AttributeValue::S(pk))
            .expression_attribute_values(":sk_prefix", AttributeValue::S("LOADOUT#".to_string()))
            .send()
            .await?;

        let mut loadouts = Vec::new();
        if let Some(items) = result.items {
            for item in items {
                if let Some(data) = item.get("data") {
                    if let AttributeValue::S(json_str) = data {
                        let loadout: WeaponLoadout = serde_json::from_str(json_str)?;
                        loadouts.push(loadout);
                    }
                }
            }
        }

        debug!("Retrieved {} loadouts for player {}", loadouts.len(), player_id);
        Ok(loadouts)
    }

    // Leaderboard Operations
    pub async fn get_top_players_by_kd(&self, limit: i32) -> Result<Vec<PlayerStats>, Box<dyn std::error::Error>> {
        let result = self.client
            .query()
            .table_name(&self.config.aws.table_name)
            .index_name("GSI1")
            .key_condition_expression("gsi1pk = :gsi1pk")
            .expression_attribute_values(":gsi1pk", AttributeValue::S("LEADERBOARD#KD".to_string()))
            .scan_index_forward(false) // Highest KD first
            .limit(limit)
            .send()
            .await?;

        let mut players = Vec::new();
        if let Some(items) = result.items {
            for item in items {
                if let Some(data) = item.get("data") {
                    if let AttributeValue::S(json_str) = data {
                        let stats: PlayerStats = serde_json::from_str(json_str)?;
                        players.push(stats);
                    }
                }
            }
        }

        debug!("Retrieved top {} players by K/D", players.len());
        Ok(players)
    }

    // Batch Operations
    pub async fn batch_save_matches(&self, matches: Vec<MatchHistory>) -> Result<(), Box<dyn std::error::Error>> {
        let chunks: Vec<_> = matches.chunks(self.config.tables.batch_size).collect();
        
        for chunk in chunks {
            let mut write_requests = Vec::new();
            
            for match_history in chunk {
                let item = match_history.to_dynamo_item(self.config.tables.ttl_days);
                let dynamo_item = self.dynamo_item_to_attributes(item);
                
                write_requests.push(WriteRequest::builder()
                    .put_request(PutRequest::builder()
                        .set_item(Some(dynamo_item))
                        .build())
                    .build());
            }

            self.client
                .batch_write_item()
                .request_items(&self.config.aws.table_name, write_requests)
                .send()
                .await?;
        }

        info!("Batch saved {} matches", matches.len());
        Ok(())
    }

    // Helper Methods
    async fn put_item(&self, item: DynamoItem) -> Result<(), DynamoError> {
        let dynamo_item = self.dynamo_item_to_attributes(item);
        
        self.client
            .put_item()
            .table_name(&self.config.aws.table_name)
            .set_item(Some(dynamo_item))
            .send()
            .await?;
        
        Ok(())
    }

    async fn get_item(&self, pk: &str, sk: &str) -> Result<Option<DynamoItem>, Box<dyn std::error::Error>> {
        let result = self.client
            .get_item()
            .table_name(&self.config.aws.table_name)
            .key("pk", AttributeValue::S(pk.to_string()))
            .key("sk", AttributeValue::S(sk.to_string()))
            .send()
            .await?;

        if let Some(item) = result.item {
            let dynamo_item = self.attributes_to_dynamo_item(item)?;
            Ok(Some(dynamo_item))
        } else {
            Ok(None)
        }
    }

    fn dynamo_item_to_attributes(&self, item: DynamoItem) -> HashMap<String, AttributeValue> {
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
        attributes
    }

    fn attributes_to_dynamo_item(&self, attributes: HashMap<String, AttributeValue>) -> Result<DynamoItem, Box<dyn std::error::Error>> {
        let pk = attributes.get("pk").and_then(|v| v.as_s().ok()).unwrap_or_default().clone();
        let sk = attributes.get("sk").and_then(|v| v.as_s().ok()).unwrap_or_default().clone();
        let gsi1pk = attributes.get("gsi1pk").and_then(|v| v.as_s().ok()).cloned();
        let gsi1sk = attributes.get("gsi1sk").and_then(|v| v.as_s().ok()).cloned();
        let ttl = attributes.get("ttl").and_then(|v| v.as_n().ok()).and_then(|n| n.parse().ok());
        let data_str = attributes.get("data").and_then(|v| v.as_s().ok()).unwrap_or_default();
        let data: Value = serde_json::from_str(data_str)?;

        Ok(DynamoItem {
            pk,
            sk,
            gsi1pk,
            gsi1sk,
            ttl,
            data,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::PlayerSettings;

    #[tokio::test]
    async fn test_player_profile_creation() {
        let profile = PlayerProfile::new(
            "TestPlayer".to_string(),
            "test@example.com".to_string(),
            "us-east-1".to_string(),
        );
        
        assert_eq!(profile.username, "TestPlayer");
        assert_eq!(profile.level, 1);
        assert_eq!(profile.xp, 0);
    }

    #[test]
    fn test_dynamo_item_conversion() {
        let profile = PlayerProfile::new(
            "TestPlayer".to_string(),
            "test@example.com".to_string(),
            "us-east-1".to_string(),
        );
        
        let item = profile.to_dynamo_item();
        assert!(item.pk.starts_with("USER#"));
        assert_eq!(item.sk, "PROFILE");
        assert!(item.gsi1pk.is_some());
    }

    #[test]
    fn test_player_stats_calculations() {
        let stats = PlayerStats {
            player_id: Uuid::new_v4(),
            total_kills: 100,
            total_deaths: 50,
            total_assists: 25,
            total_matches: 20,
            wins: 15,
            losses: 5,
            total_damage: 50000,
            total_headshots: 30,
            total_playtime_seconds: 36000,
            highest_killstreak: 15,
            favorite_weapon: Some("AK-47".to_string()),
            updated_at: chrono::Utc::now(),
        };

        assert_eq!(stats.kd_ratio(), 2.0);
        assert_eq!(stats.win_rate(), 0.75);
    }
}