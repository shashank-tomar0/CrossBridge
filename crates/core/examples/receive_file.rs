//! Example: Receive a file from another CrossBridge device
//!
//! Usage: cargo run --example receive_file -- <bind_address> <output_dir>
//! Example: cargo run --example receive_file -- 0.0.0.0:53315 ./received/

use crossbridge_core::transport::{TransportServer, receive_file};
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <bind_address> <output_dir>", args[0]);
        std::process::exit(1);
    }

    let bind_addr: std::net::SocketAddr = args[1].parse()?;
    let output_dir = Path::new(&args[2]);

    println!("CrossBridge File Receiver");
    println!("=========================");
    println!("Listening on: {}", bind_addr);
    println!("Output directory: {}", output_dir.display());
    println!();

    // Create output directory if it doesn't exist
    tokio::fs::create_dir_all(output_dir).await?;

    let server = TransportServer::bind(bind_addr).await?;
    println!("✅ Server started, waiting for connections...");

    loop {
        match server.accept().await {
            Ok(mut stream) => {
                println!("📥 Incoming connection!");
                let output_path = output_dir.join(format!("received_{}.bin", chrono::Utc::now().timestamp()));
                match receive_file(&mut stream, &output_path).await {
                    Ok(_) => {
                        println!("✅ File received successfully!");
                        println!("   Saved to: {}", output_path.display());
                    }
                    Err(e) => {
                        eprintln!("❌ Receive failed: {}", e);
                    }
                }
            }
            Err(e) => {
                eprintln!("❌ Accept failed: {}", e);
            }
        }
    }
}