use crossbridge_core::protocol::{encode_frame, frame_message, decode_frame};
use prost::Message;

// Example protobuf message for testing
#[derive(Clone, PartialEq, ::prost::Message)]
struct TestMessage {
    #[prost(string, tag = "1")]
    content: String,
}

#[test]
fn test_encode_frame() {
    let msg = TestMessage {
        content: "Hello".to_string(),
    };
    let encoded = encode_frame(&msg);
    assert!(!encoded.is_empty());
}

#[test]
fn test_frame_message() {
    let msg = TestMessage {
        content: "Hello World".to_string(),
    };
    let framed = frame_message(&msg);

    // Should have 4-byte length prefix + data
    assert!(framed.len() > 4);

    // Check length prefix
    let length = u32::from_be_bytes([framed[0], framed[1], framed[2], framed[3]]) as usize;
    assert_eq!(framed.len(), 4 + length);
}

#[test]
fn test_decode_frame() {
    let msg = TestMessage {
        content: "Decode test".to_string(),
    };
    let framed = frame_message(&msg);

    let mut buf = bytes::BytesMut::from(framed.as_slice());
    let decoded: Option<TestMessage> = decode_frame(&mut buf);

    assert!(decoded.is_some());
    assert_eq!(decoded.unwrap().content, "Decode test");
}