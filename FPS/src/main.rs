pub mod netcode;
pub mod player;
pub mod game_state;
pub mod server;
pub mod client;
pub mod config;

use server::GameServer;
use config::GameConfig;
use tracing::{info, Level};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv::dotenv().ok();
    
    let config = GameConfig::load()?;
    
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

    info!("Starting FPS Netcode Server with config: {:?}", config.server);
    
    let server = GameServer::new(&config.server_address(), config).await?;
    server.run().await?;
    
    Ok(())
}