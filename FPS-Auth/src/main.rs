mod auth;
mod config;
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
    
    let config = config::AuthConfig::load().map_err(|e| Error::from(e.to_string()))?;
    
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
    let handler_type = env::var("HANDLER_TYPE").unwrap_or_else(|_| "register".to_string());
    
    match handler_type.as_str() {
        "register" => run(service_fn(register_handler)).await,
        "login" => run(service_fn(login_handler)).await,
        "refresh" => run(service_fn(refresh_handler)).await,
        "validate" => run(service_fn(validate_handler)).await,
        "health" => run(service_fn(health_handler)).await,
        _ => {
            eprintln!("Unknown handler type: {}", handler_type);
            std::process::exit(1);
        }
    }
}