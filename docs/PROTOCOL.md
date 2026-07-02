# CrossBridge Protocol Specification

## Overview

CrossBridge uses a custom wire protocol over QUIC (HTTP/3) for reliable, encrypted P2P communication. The protocol is designed for local network discovery, secure pairing, and resumable file/data transfer.

## Goals
- Zero external dependencies for LAN operation
- Forward-secure encryption via TLS 1.3 (QUIC)
- PAKE-based pairing (SPAKE2) for password-authenticated key agreement
- Resumable chunked transfers with integrity verification
- Extensible content types (text, image, file, code snippet, link)

## Protocol Layers

```
Application:    Item Transfer, Clipboard Sync
Transport:       QUIC (quinn)
Encryption:      TLS 1.3 + optional PAKE overlay for pairing
Framing:         Protocol Buffers (delimited)
Discovery:       mDNS / UDP multicast / IPv6 link-local
```

## Packet Structure

All messages are length-delimited Protocol Buffers:

```
[4 bytes: big-endian length][n bytes: protobuf message]
```

## Message Types

### Discovery

```protobuf
message DiscoveryBeacon {
  string device_id = 1;       // UUID v4
  string device_name = 2;
  string platform = 3;         // windows, android, linux, macos, ios
  uint32 protocol_version = 4;
  uint32 quic_port = 5;
  repeated string capabilities = 6; // text, image, file, clipboard
  bytes public_key_fingerprint = 7; // SHA-256 of long-term pubkey
}
```

Devices multicast `DiscoveryBeacon` every 3 seconds on UDP port 53315.

### Pairing

Unpaired devices MUST complete PAKE before any transfer.

```protobuf
message PairingRequest {
  string device_id = 1;
  string pin = 2;             // User-entered PIN (6 digits)
  bytes ephemeral_pub = 3;     // SPAKE2 public value
}

message PairingResponse {
  enum Status {
    ACCEPTED = 0;
    REJECTED = 1;
    PIN_REQUIRED = 2;
    ALREADY_PAIRED = 3;
  }
  Status status = 1;
  bytes session_token = 2;     // Mutual auth token for future
}
```

After successful PAKE, devices exchange long-term public keys and store trust entry.

### Transfer Protocol

#### Prepare Phase

Sender sends `TransferProposal`:

```protobuf
message TransferProposal {
  string transfer_id = 1;      // UUID v4
  enum ItemType {
    TEXT = 0;
    IMAGE = 1;
    FILE = 2;
    LINK = 3;
    CODE_SNIPPET = 4;
    CLIPBOARD = 5;
  }
  ItemType item_type = 2;
  uint64 total_size = 3;
  string filename = 4;         // Optional
  string mime_type = 5;
  bytes preview_hash = 6;      // SHA-256 of first 4KB for dedup
  uint32 num_chunks = 7;
  uint32 chunk_size = 8;
  bytes checksum = 9;            // SHA-256 of full content
  map<string, string> metadata = 10; // syntax, url, etc.
}
```

Receiver responds with `TransferResponse`:

```protobuf
message TransferResponse {
  enum Status {
    ACCEPTED = 0;
    REJECTED = 1;
    DEFERRED = 2;
  }
  Status status = 1;
  string session_id = 2;       // Unique per transfer
  repeated uint32 missing_chunks = 3; // For resume
}
```

#### Streaming Phase

```protobuf
message Chunk {
  string session_id = 1;
  uint32 index = 2;
  bytes data = 3;
  bytes chunk_checksum = 4;    // Integrity per chunk
}

message ChunkAck {
  string session_id = 1;
  uint32 index = 2;
  bool success = 3;
}
```

Chunks are sent in parallel across multiple QUIC streams. Default: 4 concurrent streams.

#### Finalization Phase

```protobuf
message TransferFinalize {
  string session_id = 1;
  bytes full_checksum = 2;
}

message TransferComplete {
  string session_id = 1;
  bool success = 2;
  string storage_path = 3;     // Where receiver stored it
}
```

### Control Protocol

```protobuf
enum ControlMessage {
  PING = 0;
  PONG = 1;
  CLIPBOARD_PUSH = 2;      // Notify clipboard changed
  DEVICE_TRUST_UPDATE = 3; // Trust level changed
  TRANSFER_CANCEL = 4;
}
```

Control messages are sent on a dedicated QUIC bidirectional stream (Stream ID 0).

## State Machine

### Peer Lifecycle

```
[DISCOVERED] --(mDNS beacon)--> [UNPAIRED]
  [UNPAIRED] --(PAKE success)--> [PAIRED_TRUSTED]
  [UNPAIRED] --(PAKE fail x3)--> [BLOCKED]
[PAIRED_TRUSTED] --(user action)--> [PAIRED_FAVORITE]
[PAIRED_TRUSTED] --(violation)--> [REVOKED]
```

### Transfer Lifecycle

```
[PROPOSED] --(ACCEPTED)--> [TRANSFERRING]
  [TRANSFERRING] --(all chunks ack)--> [VERIFYING]
  [VERIFYING] --(checksum ok)--> [COMPLETED]
  [VERIFYING] --(checksum fail)--> [FAILED_RETRY]
  [TRANSFERRING] --(cancel)--> [CANCELLED]
```

## Trust Model

| Level | Behavior |
|-------|----------|
| UNKNOWN | Must prompt for every transfer |
| PAIRED | Can auto-accept text/links under 1KB |
| TRUSTED | Can auto-accept images, files under 10MB |
| FAVORITE | Can auto-accept anything, clipboard sync enabled |

## Resumption

Transfers support resumable chunked download. On reconnection:
1. Sender re-proposes with same `transfer_id`
2. Receiver checks local storage for existing chunks via `preview_hash`
3. Receiver responds with `missing_chunks` list
4. Sender sends only missing chunks

## Security Considerations

1. **Transport**: All data over QUIC with TLS 1.3. No plaintext ever.
2. **Authentication**: PAKE (SPAKE2) means PIN never leaves device. Not sent over wire.
3. **Identity**: Long-term Ed25519 keypairs. Fingerprint shown as QR code / hex for verification.
4. **Forward Secrecy**: New TLS session per connection. No long-term key exposure.
5. **Abuse Mitigation**: Rate limit pairing attempts. Exponential backoff on PIN failure.
6. **Content Validation**: MIME type filtering, file extension whitelist, size caps per trust level.

## Version History

- v1.0: Initial protocol (QUIC + Protobuf + PAKE)
