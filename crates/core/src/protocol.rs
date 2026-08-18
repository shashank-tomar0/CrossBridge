//! The CrossBridge control protocol.
//!
//! A tiny offer/accept handshake spoken on our custom ALPN. The heavy lifting
//! of moving bytes — chunking, BLAKE3 verification, resume — is handled by
//! iroh-blobs; this protocol only negotiates *what* to transfer and *whether*
//! the receiver accepts it.
//!
//! Wire format: each [`ControlMsg`] is sent as a length-delimited frame — a
//! 4-byte big-endian length prefix followed by the postcard-encoded body.

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::error::{Error, Result};

/// ALPN identifier for the CrossBridge control protocol.
pub const CONTROL_ALPN: &[u8] = b"crossbridge/control/1";

/// Maximum size, in bytes, of a single encoded control message. Guards the
/// framed reader against a peer announcing an absurd length.
pub const MAX_MSG_LEN: usize = 64 * 1024;

/// An offer to send a single file to a peer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    /// Opaque id correlating this transfer across both devices.
    pub transfer_id: String,
    /// Original file name (no path component).
    pub file_name: String,
    /// Total size in bytes.
    pub size: u64,
    /// BLAKE3 hash (32 bytes) of the file content. The receiver fetches exactly
    /// this hash from the sender's blob service, so the bytes are verified.
    pub hash: [u8; 32],
}

/// The receiver's decision about an [`Offer`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum OfferResponse {
    /// The receiver accepts and will fetch the blob.
    Accept,
    /// The receiver declines; nothing further is sent.
    Reject,
}

/// Sent by the receiver once the transfer has completed (or failed) on its
/// side, so the sender can report an accurate final outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    /// File received and verified; saved at the given absolute path.
    Completed { path: String },
    /// The transfer failed on the receiver, with a human-readable reason.
    Failed { reason: String },
}

/// Messages exchanged on the control stream, in order:
/// sender → [`Offer`], receiver → [`OfferResponse`], receiver → [`Outcome`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControlMsg {
    /// An offer to send a file.
    Offer(Offer),
    /// A response to an offer.
    OfferResponse(OfferResponse),
    /// The final outcome, reported by the receiver.
    Outcome(Outcome),
}

/// Encode a message as a length-delimited postcard frame.
pub fn frame(msg: &ControlMsg) -> Result<Vec<u8>> {
    let body = postcard::to_stdvec(msg).map_err(Error::protocol)?;
    if body.len() > MAX_MSG_LEN {
        return Err(Error::protocol("control message exceeds maximum size"));
    }
    let mut out = Vec::with_capacity(4 + body.len());
    out.extend_from_slice(&(body.len() as u32).to_be_bytes());
    out.extend_from_slice(&body);
    Ok(out)
}

/// Write a single control message to an async stream.
pub async fn write_msg<W: AsyncWrite + Unpin>(w: &mut W, msg: &ControlMsg) -> Result<()> {
    let bytes = frame(msg)?;
    w.write_all(&bytes).await?;
    w.flush().await?;
    Ok(())
}

/// Read a single control message from an async stream.
pub async fn read_msg<R: AsyncRead + Unpin>(r: &mut R) -> Result<ControlMsg> {
    let mut len_buf = [0u8; 4];
    r.read_exact(&mut len_buf).await?;
    let len = u32::from_be_bytes(len_buf) as usize;
    if len > MAX_MSG_LEN {
        return Err(Error::protocol("control frame length exceeds maximum"));
    }
    let mut body = vec![0u8; len];
    r.read_exact(&mut body).await?;
    postcard::from_bytes(&body).map_err(Error::protocol)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offer_roundtrips_through_a_frame() {
        let msg = ControlMsg::Offer(Offer {
            transfer_id: "abc-123".into(),
            file_name: "photo.jpg".into(),
            size: 4096,
            hash: [7u8; 32],
        });
        let framed = frame(&msg).unwrap();
        // 4-byte length prefix + body.
        let len = u32::from_be_bytes(framed[..4].try_into().unwrap()) as usize;
        assert_eq!(len, framed.len() - 4);
        let decoded: ControlMsg = postcard::from_bytes(&framed[4..]).unwrap();
        assert_eq!(decoded, msg);
    }

    #[tokio::test]
    async fn messages_stream_in_order() {
        let mut buf: Vec<u8> = Vec::new();
        write_msg(&mut buf, &ControlMsg::OfferResponse(OfferResponse::Accept))
            .await
            .unwrap();
        write_msg(
            &mut buf,
            &ControlMsg::Outcome(Outcome::Completed { path: "/tmp/x".into() }),
        )
        .await
        .unwrap();

        let mut cursor = std::io::Cursor::new(buf);
        let a = read_msg(&mut cursor).await.unwrap();
        let b = read_msg(&mut cursor).await.unwrap();
        assert_eq!(a, ControlMsg::OfferResponse(OfferResponse::Accept));
        assert_eq!(b, ControlMsg::Outcome(Outcome::Completed { path: "/tmp/x".into() }));
    }
}
