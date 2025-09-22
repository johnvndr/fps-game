mod config;
mod handlers;
mod matchmaker;
mod models;

use handlers::{health_handler, queue_handler, regions_handler, status_handler};
use lambda_runtime::{run, service_fn, Error};
use std::env;
use tracing::Level;
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<(), Error> {
    dotenv::dotenv().ok();
    
    let config = config::MatchmakingConfig::load().map_err(|e| Error::from(e.to_string()))?;
    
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
    let handler_type = env::var("HANDLER_TYPE").unwrap_or_else(|_| "queue".to_string());
    
    match handler_type.as_str() {
        "queue" => run(service_fn(queue_handler)).await,
        "status" => run(service_fn(status_handler)).await,
        "health" => run(service_fn(health_handler)).await,
        "regions" => run(service_fn(regions_handler)).await,
        _ => {
            eprintln!("Unknown handler type: {}", handler_type);
            std::process::exit(1);
        }
    }
}