use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::UdpSocket;
use tokio::sync::RwLock;
use tokio::time::{interval, Duration};
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::game_state::GameState;
use crate::netcode::{ClientConnection, NetworkPacket, PacketType};
use crate::player::{Player, MovementInput};
use crate::config::GameConfig;

pub struct GameServer {
    socket: Arc<UdpSocket>,
    game_state: Arc<RwLock<GameState>>,
    clients: Arc<RwLock<HashMap<SocketAddr, ClientConnection>>>,
    config: GameConfig,
}

impl GameServer {
    pub async fn new(addr: &str, config: GameConfig) -> Result<Self, Box<dyn std::error::Error>> {
        let socket = UdpSocket::bind(addr).await?;
        info!("Server listening on {}", addr);

        Ok(Self {
            socket: Arc::new(socket),
            game_state: Arc::new(RwLock::new(GameState::new())),
            clients: Arc::new(RwLock::new(HashMap::new())),
            config,
        })
    }

    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error>> {
        let socket_clone = Arc::clone(&self.socket);
        let game_state_clone = Arc::clone(&self.game_state);
        let clients_clone = Arc::clone(&self.clients);
        let config_clone = self.config.clone();

        // Start game loop
        let game_loop = tokio::spawn(async move {
            Self::game_loop(game_state_clone, clients_clone, socket_clone, config_clone).await;
        });

        // Handle incoming packets
        let mut buf = [0; 1400];
        loop {
            match self.socket.recv_from(&mut buf).await {
                Ok((len, addr)) => {
                    if let Err(e) = self.handle_packet(&buf[..len], addr).await {
                        error!("Error handling packet from {}: {}", addr, e);
                    }
                }
                Err(e) => {
                    error!("Error receiving packet: {}", e);
                }
            }
        }
    }

    async fn game_loop(
        game_state: Arc<RwLock<GameState>>,
        clients: Arc<RwLock<HashMap<SocketAddr, ClientConnection>>>,
        socket: Arc<UdpSocket>,
        config: GameConfig,
    ) {
        let mut interval = interval(Duration::from_millis(1000 / config.server.tick_rate));
        let delta_time = 1.0 / config.server.tick_rate as f32;

        loop {
            interval.tick().await;

            // Update game state
            {
                let mut state = game_state.write().await;
                state.tick(delta_time, &config.movement);
            }

            // Send game state to all clients
            let snapshot = {
                let state = game_state.read().await;
                state.get_players_snapshot()
            };

            let packet = NetworkPacket::new(
                PacketType::GameStateUpdate {
                    players: snapshot,
                    tick: {
                        let state = game_state.read().await;
                        state.tick
                    },
                },
                0,
            );

            if let Ok(data) = packet.serialize() {
                let clients_guard = clients.read().await;
                for client in clients_guard.values() {
                    if let Err(e) = socket.send_to(&data, client.addr).await {
                        warn!("Failed to send to {}: {}", client.addr, e);
                    }
                }
            }
        }
    }

    async fn handle_packet(
        &self,
        data: &[u8],
        addr: SocketAddr,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let packet = NetworkPacket::deserialize(data)?;

        match packet.packet_type {
            PacketType::PlayerJoin { player_id } => {
                info!("Player {} joining from {}", player_id, addr);
                
                let connection = ClientConnection::new(player_id, addr);
                self.clients.write().await.insert(addr, connection);
                
                let player = Player::new(player_id);
                self.game_state.write().await.add_player(player);
            }
            
            PacketType::PlayerLeave { player_id } => {
                info!("Player {} leaving", player_id);
                self.clients.write().await.remove(&addr);
                self.game_state.write().await.remove_player(&player_id);
            }
            
            PacketType::MovementUpdate { player_id, input, sequence } => {
                // Update client sequence
                if let Some(client) = self.clients.write().await.get_mut(&addr) {
                    client.last_sequence = sequence;
                }
                
                // Update player movement
                self.game_state.write().await.update_player_movement(
                    &player_id,
                    &input,
                    1.0 / self.config.server.tick_rate as f32,
                    &self.config.movement,
                );
            }
            
            PacketType::Ping { timestamp } => {
                let pong = NetworkPacket::new(
                    PacketType::Pong { timestamp },
                    packet.sequence,
                );
                
                if let Ok(data) = pong.serialize() {
                    self.socket.send_to(&data, addr).await?;
                }
            }
            
            _ => {
                warn!("Unhandled packet type from {}", addr);
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio_test;

    #[tokio::test]
    async fn test_server_creation() {
        let result = GameServer::new("127.0.0.1:0").await;
        assert!(result.is_ok());
    }
}