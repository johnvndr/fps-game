use nalgebra::{Vector3, Unit};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::config::MovementConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub id: Uuid,
    pub position: Vector3<f32>,
    pub velocity: Vector3<f32>,
    pub rotation: Vector3<f32>,
    pub health: f32,
    pub is_sprinting: bool,
    pub is_crouching: bool,
    pub is_prone: bool,
    pub is_jumping: bool,
    pub last_update: u64,
}

impl Player {
    pub fn new(id: Uuid) -> Self {
        Self {
            id,
            position: Vector3::zeros(),
            velocity: Vector3::zeros(),
            rotation: Vector3::zeros(),
            health: 100.0,
            is_sprinting: false,
            is_crouching: false,
            is_prone: false,
            is_jumping: false,
            last_update: 0,
        }
    }

    pub fn update_movement(&mut self, input: &MovementInput, delta_time: f32, config: &MovementConfig) {
        let speed = match (self.is_sprinting, self.is_crouching, self.is_prone) {
            (true, false, false) => config.sprint_speed,
            (_, true, false) => config.crouch_speed,
            (_, _, true) => config.prone_speed,
            _ => config.walk_speed,
        };

        self.velocity = Vector3::new(
            input.move_x * speed,
            self.velocity.y,
            input.move_z * speed,
        );

        self.position += self.velocity * delta_time;
        self.rotation = Vector3::new(input.pitch, input.yaw, 0.0);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovementInput {
    pub move_x: f32,
    pub move_z: f32,
    pub pitch: f32,
    pub yaw: f32,
    pub jump: bool,
    pub sprint: bool,
    pub crouch: bool,
    pub prone: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_player_creation() {
        let id = Uuid::new_v4();
        let player = Player::new(id);
        assert_eq!(player.id, id);
        assert_eq!(player.health, 100.0);
    }

    #[test]
    fn test_movement_update() {
        let mut player = Player::new(Uuid::new_v4());
        let input = MovementInput {
            move_x: 1.0,
            move_z: 0.0,
            pitch: 0.0,
            yaw: 0.0,
            jump: false,
            sprint: false,
            crouch: false,
            prone: false,
        };

        player.update_movement(&input, 1.0);
        assert_eq!(player.velocity.x, 4.5);
    }
}