# CrossBridge Architecture

## System Overview

CrossBridge is a secure cross-device sharing system that operates entirely on the local network without cloud dependency. It consists of three main layers:

```
┌─────────────────────────────────────────────────────┐
│                   APPLICATION                        │
│  ┌──────────┐  ┌──────────┐  ┌─────────────────┐  │
│  │ Desktop  │  │ Android  │  │    CLI Tools    │  │
│  │ (Tauri)  │  │(Compose) │  │                 │  │
│  └────┬─────┘  └────┬─────┘  └────────┬────────┘  │
└───────┼─────────────┼────────────────┼────────────┘
        │             │                │
        └─────────────┼────────────────┘
                      │
┌─────────────────────┼──────────────────────────────┐
│                     │         CORE LIBRARY         │
│  ┌──────────────────┴───────────────────────┐     │
│  │          crossbridge-core                  │     │
│  │  ┌──────────────┐  ┌─────────────────┐   │     │
│  │  │ discovery.rs │  │   pairing.rs    │   │     │
│  │  │ (mDNS, UDP)  │  │ (SPAKE2, trust) │   │     │
│  │  └────┬─────────┘  └─────────────────┘   │     │
│  │       │                                   │     │
│  │  ┌────┴─────────┐  ┌─────────────────┐   │     │
│  │  │ transport.rs   │  │  transfer.rs     │   │     │
│  │  │ (TCP/QUIC)     │  │  (orchestration) │   │     │
│  │  └────────────────┘  └─────────────────┘   │     │
│  │       │                                   │     │
│  │  ┌────┴─────────┐  ┌─────────────────┐   │     │
│  │  │ protocol.rs    │  │  storage.rs      │   │     │
│  │  │ (Protobuf)     │  │  (SQLite,sled)  │   │     │
│  │  └────────────────┘  └─────────────────┘   │     │
│  │       │                                   │     │
│  │  ┌────┴─────────┐  ┌─────────────────┐   │     │
│  │  │ crypto.rs      │  │  error.rs        │   │     │
│  │  │ (Ed25519)      │  │  (types)         │   │     │
│  │  └────────────────┘  └─────────────────┘   │     │
│  └────────────────────────────────────────────┘     │
└─────────────────────────────────────────────────────┘
```

## Module Responsibilities

### crypto.rs
- **Purpose**: Device identity and key management
- **Key Structures**: `DeviceIdentity`, `PairingSession`
- **Algorithms**: Ed25519 (signing), SHA-256 (hashing)
- **Output**: Device fingerprint, signatures

### discovery.rs
- **Purpose**: Find peers on local network
- **Key Structures**: `DiscoveryService`, `DiscoveredDevice`
- **Protocol**: UDP multicast on port 53315
- **Output**: List of available devices

### transport.rs
- **Purpose**: Reliable data transfer between peers
- **Key Structures**: `TransportServer`, `TransportClient`
- **Protocol**: TCP (MVP), QUIC (production target)
- **Output**: Bidirectional byte streams

### protocol.rs
- **Purpose**: Binary wire format encoding/decoding
- **Key Functions**: `encode_frame()`, `decode_frame()`, `frame_message()`
- **Format**: Length-delimited Protocol Buffers
- **Output**: Serialized bytes

### transfer.rs
- **Purpose**: Orchestrate file transfers
- **Key Structures**: `TransferManager`, `TransferEvent`
- **Features**: Checksum verification, chunking, resume
- **Output**: Transfer session IDs

### storage.rs
- **Purpose**: Persistent data storage
- **Key Structures**: `Storage`
- **Backend**: sled (hot path), SQLite (history)
- **Output**: Queryable transfer history

### pairing.rs
- **Purpose**: Device pairing and trust management
- **Key Structures**: `PairingManager`, `PairedDevice`, `TrustLevel`
- **Features**: QR codes, PIN verification, trust levels
- **Output**: Paired device registry

### error.rs
- **Purpose**: Unified error types
- **Key Structures**: `CrossBridgeError`, `Result<T>`
- **Covers**: IO, network, crypto, protocol, storage errors

## Data Flow

### Discovery
1. Device starts `DiscoveryService`
2. Broadcasts beacon every 3 seconds via UDP multicast
3. Other devices receive beacon and add to discovered list
4. Stale devices cleaned up after 15 seconds

### Pairing
1. User clicks "Show QR" on one device
2. Other device scans QR and enters PIN
3. SPAKE2 key exchange completes
4. Devices exchange Ed25519 public keys
5. Trust level set to `Paired`

### File Transfer
1. User selects target device
2. Sender creates `TransferProposal` with metadata
3. Receiver responds with `TransferResponse` (accept/reject)
4. Sender streams chunks over TCP
5. Receiver verifies checksum
6. Both parties log to SQLite

## Security Boundaries

```
┌────────────────────────────────┐
│          User Space            │
│  ┌────────────────────────┐   │
│  │    Application UI      │   │
│  └──────────┬─────────────┘   │
│             │ Bypass?          │
│  ┌──────────┴─────────────┐   │
│  │     Tauri/Kotlin       │    │   ← Platform sandbox
│  │       (Bridge)         │    │
│  └──────────┬─────────────┘   │
│             │ FFI               │
│  ┌──────────┴─────────────┐   │
│  │    crossbridge-core    │    │   ← Memory-safe Rust
│  │    (crypto, protocol)  │    │
│  └──────────┬─────────────┘   │
│             │ Network           │
│  ┌──────────┴─────────────┐   │
│  │       TCP/QUIC         │    │   ← TLS 1.3 encrypted
│  └────────────────────────┘    │
└────────────────────────────────┘
```

## Performance Characteristics

| Operation | Latency | Throughput |
|-----------|---------|------------|
| Discovery | ~3s | N/A |
| Pairing | ~500ms | N/A |
| Connection | ~10ms | N/A |
| Transfer | N/A | WiFi-limited |
| History query | ~50ms | N/A |

## Error Handling Strategy

All operations return `Result<T> = std::result::Result<T, CrossBridgeError>`

Error conversion chain:
```
std::io::Error  → CrossBridgeError::Io
quinn::Error    → CrossBridgeError::QuicConnectionFailed
serde::Error    → CrossBridgeError::ProtocolError
 Browse more provider timeoutms
```