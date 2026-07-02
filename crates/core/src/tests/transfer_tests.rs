use crossbridge_core::transfer::TransferManager;

#[test]
fn test_transfer_manager_creation() {
    let manager = TransferManager::new();
    // Just verify it doesn't panic
}

#[test]
fn test_verify_checksum_correct() {
    let data = b"hello world";
    let mut hasher = sha2::Sha256::new();
    hasher.update(data);
    let checksum = hasher.finalize().to_vec();

    assert!(TransferManager::verify_checksum(data, &checksum));
}

#[test]
fn test_verify_checksum_incorrect() {
    let data = b"hello world";
    let wrong_hash = vec![0u8; 32];

    assert!(!TransferManager::verify_checksum(data, &wrong_hash));
}

#[tokio::test]
async fn test_send_file_nonexistent() {
    let manager = TransferManager::new();
    let path = std::path::Path::new("/nonexistent/file.txt");
    let result = manager.send_file(path, "127.0.0.1:53315").await;
    assert!(result.is_err());
}