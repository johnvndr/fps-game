use std::collections::HashMap;
use uuid::Uuid;
use crate::player::{Player, MovementInput};
use crate::netcode::LagCompensation;
use crate::config::MovementConfig;

#[derive(Debug)]
pub struct GameState {
    pub players: HashMap<Uuid, Player>,
    pub tick: u64,
    pub lag_compensation: LagCompensation,
}

impl GameState {
    pub fn new() -> Self {
        Self {
            players: HashMap::new(),
            tick: 0,
            lag_compensation: LagCompensation::new(),
        }
    }

    pub fn add_player(&mut self, player: Player) {
        self.players.insert(player.id, player);
    }

    pub fn remove_player(&mut self, player_id: &Uuid) {
        self.players.remove(player_id);
    }

    pub fn update_player_movement(&mut self, player_id: &Uuid, input: &MovementInput, delta_time: f32, config: &MovementConfig) {
        if let Some(player) = self.players.get_mut(player_id) {
            player.is_sprinting = input.sprint;
            player.is_crouching = input.crouch;
            player.is_prone = input.prone;
            player.is_jumping = input.jump;
            player.update_movement(input, delta_time, config);
            player.last_update = self.tick;
            
            // Store for lag compensation
            let timestamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64;
            self.lag_compensation.store_player_state(player, timestamp);
        }
    }

    pub fn tick(&mut self, delta_time: f32, config: &MovementConfig) {
        self.tick += 1;
        
        // Apply gravity and physics to all players
        for player in self.players.values_mut() {
            if player.is_jumping && player.velocity.y <= 0.0 {
                player.velocity.y = config.jump_velocity;
                player.is_jumping = false;
            }
            
            // Apply gravity
            player.velocity.y -= config.gravity * delta_time;
            
            // Ground check (simplified)
            if player.position.y <= 0.0 {
                player.position.y = 0.0;
                player.velocity.y = 0.0;
            }
        }
    }

    pub fn get_players_snapshot(&self) -> Vec<Player> {
        self.players.values().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_game_state_creation() {
        let game_state = GameState::new();
        assert_eq!(game_state.tick, 0);
        assert!(game_state.players.is_empty());
    }

    #[test]
    fn test_add_remove_player() {
        let mut game_state = GameState::new();
        let player = Player::new(Uuid::new_v4());
        let player_id = player.id;
        
        game_state.add_player(player);
        assert!(game_state.players.contains_key(&player_id));
        
        game_state.remove_player(&player_id);
        assert!(!game_state.players.contains_key(&player_id));
    }

    #[test]
    fn test_tick_updates() {
        let mut game_state = GameState::new();
        let initial_tick = game_state.tick;
        
        game_state.tick(0.016);
        assert_eq!(game_state.tick, initial_tick + 1);
    }
}