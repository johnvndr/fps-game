mod config;
mod database;
mod handlers;
mod models;

use handlers::*;
use lambda_runtime::{run, service_fn, Error};
use std::env;
use tracing::Level;
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<(), Error> {
    dotenv::dotenv().ok();
    
    let config = config::DatabaseConfig::load().map_err(|e| Error::from(e.to_string()))?;
    
    let log_level = match config.logging.level.to_lowercase().as_str() {
        "trace" => Level::TRACE,
        "debug" => Level::DEBUG,
        "info" => Level::INFO,
        "warn" => Level::WARN,
        "error" => Level::ERROR,
        _ => Level::INFO,
    };
    
    tracing_subscriber::fmt()
        .with_max_level(log_level)
        .init();

    // Determine which handler to use based on environment variable
    let handler_type = env::var("HANDLER_TYPE").unwrap_or_else(|_| "create_player".to_string());
    
    match handler_type.as_str() {
        "create_player" => run(service_fn(create_player_handler)).await,
        "get_player" => run(service_fn(get_player_handler)).await,
        "save_match" => run(service_fn(save_match_handler)).await,
        "get_player_stats" => run(service_fn(get_player_stats_handler)).await,
        "update_player_stats" => run(service_fn(update_player_stats_handler)).await,
        "get_leaderboard" => run(service_fn(get_leaderboard_handler)).await,
        "save_loadout" => run(service_fn(save_loadout_handler)).await,
        "get_player_loadouts" => run(service_fn(get_player_loadouts_handler)).await,
        "get_match_history" => run(service_fn(get_match_history_handler)).await,
        _ => {
            eprintln!("Unknown handler type: {}", handler_type);
            std::process::exit(1);
        }
    }
}