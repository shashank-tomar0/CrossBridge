use crossbridge_core::crypto::{DeviceIdentity, PairingSession};

#[test]
fn test_device_identity_generation() {
    let identity = DeviceIdentity::generate();
    let fingerprint = identity.fingerprint();
    assert_eq!(fingerprint.len(), 16);
}

#[test]
fn test_device_identity_consistency() {
    let identity = DeviceIdentity::generate();
    let fp1 = identity.fingerprint();
    let fp2 = identity.fingerprint();
    assert_eq!(fp1, fp2);
}

#[test]
fn test_pairing_session_success() {
    let mut session = PairingSession::new("123456".to_string());
    assert!(session.verify_pin("123456"));
    assert!(session.completed);
}

#[test]
fn test_pairing_session_failure() {
    let mut session = PairingSession::new("123456".to_string());
    assert!(!session.verify_pin("wrong"));
    assert!(!session.completed);
}