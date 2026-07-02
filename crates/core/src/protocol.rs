//! Protocol Buffer definitions and wire format helpers

use bytes::{BufMut, BytesMut};
use prost::Message;

/// Wire framing: length-delimited protobuf messages
pub fn encode_frame<M: Message>(msg: &M) -> Vec<u8> {
    let mut buf = Vec::with_capacity(msg.encoded_len());
    msg.encode(&mut buf).expect("encode always succeeds");
    buf
}

/// Frame a protobuf message with a 4-byte big-endian length prefix
pub fn frame_message<M: Message>(msg: &M) -> Vec<u8> {
    let data = encode_frame(msg);
    let len = data.len() as u32;
    let mut framed = Vec::with_capacity(4 + data.len());
    framed.put_u32(len);
    framed.extend_from_slice(&data);
    framed
}

/// Decode a length-delimited frame from the buffer
pub fn decode_frame<M: Message + Default>(buf: &mut BytesMut) -> Option<M> {
    if buf.len() < 4 {
        return None;
    }
    let len = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    if buf.len() < 4 + len {
        return None;
    }
    buf.advance(4);
    let msg = M::decode(&buf[..len]).ok()?;
    buf.advance(len);
    Some(msg)
}