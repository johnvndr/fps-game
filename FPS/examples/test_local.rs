use fps_netcode::client::TestClient;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Starting local test with multiple clients...");

    // Start server in background (you need to run `cargo run` in another terminal)
    sleep(Duration::from_secs(1)).await;

    // Create multiple test clients
    let mut handles = vec![];

    for i in 0..3 {
        let handle = tokio::spawn(async move {
            let mut client = TestClient::new("127.0.0.1:7777").await.unwrap();
            println!("Client {} starting test", i);
            client.run_test().await.unwrap();
            println!("Client {} finished", i);
        });
        handles.push(handle);
        
        // Stagger client connections
        sleep(Duration::from_millis(500)).await;
    }

    // Wait for all clients to finish
    for handle in handles {
        handle.await?;
    }

    println!("All clients finished testing!");
    Ok(())
}