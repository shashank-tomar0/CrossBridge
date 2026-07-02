//! TCP transport layer (simplified for demo)
//!
//! Uses TCP for reliable local file transfer.
//! In production, this would be upgraded to QUIC.

use crate::error::{CrossBridgeError, Result};
use std::net::SocketAddr;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// TCP server for receiving incoming connections
pub struct TransportServer {
    listener: TcpListener,
}

impl TransportServer {
    pub async fn bind(addr: SocketAddr) -> Result<Self> {
        let listener = TcpListener::bind(addr).await
            .map_err(|e| CrossBridgeError::Io(e))?;
        Ok(Self { listener })
    }

    pub async fn accept(&self) -> Result<TcpStream> {
        let (stream, _addr) = self.listener.accept().await
            .map_err(|e| CrossBridgeError::Io(e))?;
        Ok(stream)
    }
}

/// TCP client for outgoing connections
pub struct TransportClient;

impl TransportClient {
    pub async fn connect(addr: SocketAddr) -> Result<TcpStream> {
        let stream = TcpStream::connect(addr).await
            .map_err(|e| CrossBridgeError::Io(e))?;
        Ok(stream)
    }
}

/// Send a file over TCP stream
pub async fn send_file(stream: &mut TcpStream, file_path: &std::path::Path) -> Result<()> {
    let content = tokio::fs::read(file_path).await
        .map_err(|e| CrossBridgeError::Io(e))?;

    // Send file size (8 bytes, big-endian)
    let size = content.len() as u64;
    stream.write_all(&size.to_be_bytes()).await
        .map_err(|e| CrossBridgeError::Io(e))?;

    // Send file content
    stream.write_all(&content).await
        .map_err(|e| CrossBridgeError::Io(e))?;

    Ok(())
}

/// Receive a file from TCP stream
pub async fn receive_file(stream: &mut TcpStream, output_path: &std::path::Path) -> Result<()> {
    // Read file size (8 bytes)
    let mut size_buf = [0u8; 8];
    stream.read_exact(&mut size_buf).await
        .map_err(|e| CrossBridgeError::Io(e))?;
    let size = u64::from_be_bytes(size_buf);

    // Read file content
    let mut buffer = vec![0u8; size as usize];
    stream.read_exact(&mut buffer).await
        .map_err(|e| CrossBridgeError::Io(e))?;

    tokio::fs::write(output_path, buffer).await
        .map_err(|e| CrossBridgeError::Io(e))?;

    Ok(())
}