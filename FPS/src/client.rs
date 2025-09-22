use std::net::SocketAddr;
use tokio::net::UdpSocket;
use tokio::time::{interval, Duration};
use uuid::Uuid;

use crate::netcode::{NetworkPacket, PacketType};
use crate::player::MovementInput;

pub struct TestClient {
    socket: UdpSocket,
    server_addr: SocketAddr,
    player_id: Uuid,
    sequence: u32,
}

impl TestClient {
    pub async fn new(server_addr: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let socket = UdpSocket::bind("0.0.0.0:0").await?;
        let server_addr: SocketAddr = server_addr.parse()?;
        let player_id = Uuid::new_v4();

        Ok(Self {
            socket,
            server_addr,
            player_id,
            sequence: 0,
        })
    }

    pub async fn connect(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let packet = NetworkPacket::new(
            PacketType::PlayerJoin { player_id: self.player_id },
            self.sequence,
        );
        self.sequence += 1;

        let data = packet.serialize()?;
        self.socket.send_to(&data, self.server_addr).await?;
        println!("Connected to server as player {}", self.player_id);
        Ok(())
    }

    pub async fn send_movement(&mut self, input: MovementInput) -> Result<(), Box<dyn std::error::Error>> {
        let packet = NetworkPacket::new(
            PacketType::MovementUpdate {
                player_id: self.player_id,
                input,
                sequence: self.sequence,
            },
            self.sequence,
        );
        self.sequence += 1;

        let data = packet.serialize()?;
        self.socket.send_to(&data, self.server_addr).await?;
        Ok(())
    }

    pub async fn run_test(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.connect().await?;

        let mut interval = interval(Duration::from_millis(50)); // 20Hz client updates
        let mut move_forward = true;

        for i in 0..100 {
            interval.tick().await;

            let input = MovementInput {
                move_x: if move_forward { 1.0 } else { -1.0 },
                move_z: 0.0,
                pitch: 0.0,
                yaw: i as f32 * 0.1,
                jump: i % 30 == 0,
                sprint: i % 60 < 30,
                crouch: false,
                prone: false,
            };

            self.send_movement(input).await?;

            if i % 50 == 0 {
                move_forward = !move_forward;
                println!("Client {} - Tick {}: Moving {}", 
                    self.player_id, i, if move_forward { "forward" } else { "backward" });
            }
        }

        Ok(())
    }
}