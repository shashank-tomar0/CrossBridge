use crossbridge_core::discovery::DiscoveryService;

#[test]
fn test_discovery_service_creation() {
    let service = DiscoveryService::new(
        "test-device".to_string(),
        53315,
        "Test Device".to_string(),
        "windows".to_string(),
        vec!["file".to_string()],
        "aabbccdd".to_string(),
    );

    // Just verify it doesn't panic
    assert_eq!(service.get_discovered().len(), 0);
}