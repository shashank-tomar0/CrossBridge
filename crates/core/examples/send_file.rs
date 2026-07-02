//! Example: Send a file to another CrossBridge device
//!
//! Usage: cargo run --example send_file -- <address> <file_path>
//! Example: cargo run --example send_file -- 192.168.1.100:53315 ./document.pdf

use crossbridge_core::transfer::TransferManager;
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <address> <file_path>", args[0]);
        std::process::exit(1);
    }

    let address = &args[1];
    let file_path = Path::new(&args[2]);

    println!("CrossBridge File Sender");
    println!("=======================");
    println!("Target: {}", address);
    println!("File: {}", file_path.display());
    println!();

    if !file_path.exists() {
        eprintln!("Error: File does not exist");
        std::process::exit(1);
    }

    let manager = TransferManager::new();
    match manager.send_file(file_path, address).await {
        Ok(session_id) => {
            println!("✅ File sent successfully!");
            println!("Session ID: {}", session_id);
        }
        Err(e) => {
            eprintln!("❌ Transfer failed: {}", e);
            std::process::exit(1);
        }
    }

    Ok(())
}