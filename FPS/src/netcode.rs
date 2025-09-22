use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use crate::player::{Player, MovementInput};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PacketType {
    PlayerJoin { player_id: Uuid },
    PlayerLeave { player_id: Uuid },
    MovementUpdate { player_id: Uuid, input: MovementInput, sequence: u32 },
    GameStateUpdate { players: Vec<Player>, tick: u64 },
    Ping { timestamp: u64 },
    Pong { timestamp: u64 },
}

#[derive(Debug, Clone)]
pub struct NetworkPacket {
    pub packet_type: PacketType,
    pub timestamp: u64,
    pub sequence: u32,
}

impl NetworkPacket {
    pub fn new(packet_type: PacketType, sequence: u32) -> Self {
        Self {
            packet_type,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
            sequence,
        }
    }

    pub fn serialize(&self) -> Result<Vec<u8>, bincode::Error> {
        bincode::serialize(self)
    }

    pub fn deserialize(data: &[u8]) -> Result<Self, bincode::Error> {
        bincode::deserialize(data)
    }
}

#[derive(Debug)]
pub struct ClientConnection {
    pub player_id: Uuid,
    pub addr: std::net::SocketAddr,
    pub last_sequence: u32,
    pub last_ping: u64,
    pub rtt: u64,
}

impl ClientConnection {
    pub fn new(player_id: Uuid, addr: std::net::SocketAddr) -> Self {
        Self {
            player_id,
            addr,
            last_sequence: 0,
            last_ping: 0,
            rtt: 0,
        }
    }
}

#[derive(Debug)]
pub struct LagCompensation {
    player_history: HashMap<Uuid, Vec<(u64, Player)>>,
}

impl LagCompensation {
    pub fn new() -> Self {
        Self {
            player_history: HashMap::new(),
        }
    }

    pub fn store_player_state(&mut self, player: &Player, timestamp: u64) {
        let history = self.player_history.entry(player.id).or_insert_with(Vec::new);
        history.push((timestamp, player.clone()));
        
        // Keep only configured history duration
        history.retain(|(t, _)| timestamp - t < 1000); // Will be configurable via GameConfig
    }

    pub fn get_player_at_time(&self, player_id: &Uuid, timestamp: u64) -> Option<Player> {
        let history = self.player_history.get(player_id)?;
        
        // Find closest state to requested timestamp
        history.iter()
            .min_by_key(|(t, _)| (timestamp as i64 - *t as i64).abs())
            .map(|(_, player)| player.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_packet_serialization() {
        let packet = NetworkPacket::new(
            PacketType::Ping { timestamp: 12345 },
            1
        );
        
        let serialized = packet.serialize().unwrap();
        let deserialized = NetworkPacket::deserialize(&serialized).unwrap();
        
        assert_eq!(packet.sequence, deserialized.sequence);
    }

    #[test]
    fn test_lag_compensation() {
        let mut lag_comp = LagCompensation::new();
        let player = Player::new(Uuid::new_v4());
        
        lag_comp.store_player_state(&player, 1000);
        let retrieved = lag_comp.get_player_at_time(&player.id, 1000);
        
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().id, player.id);
    }
}