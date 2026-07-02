# CrossBridge

Secure cross-device data sharing for PC and mobile. No cloud. No browser hacks.

## Architecture

```
CrossBridge/
├── crates/core/          # Shared Rust core (QUIC, Protocol, Crypto, Storage)
├── desktop/              # Tauri + React desktop app
├── android/              # Kotlin + Compose Android app
├── proto/                # Protocol Buffer definitions
├── docs/                 # Protocol spec & security model
└── benches/              # Performance benchmarks
```

## Quick Start

### Prerequisites
- Rust 1.75+
- Node.js 18+ (for desktop app)
- Android SDK + NDK (for Android app)

### Desktop
```bash
cd desktop
npm install
npm run tauri dev
```

### Android
```bash
cd android
./gradlew assembleDebug
```

## Features

- **Nearby Transfer**: QUIC-based file, text, image sharing over LAN/hotspot
- **Clipboard Sync**: Encrypted clipboard sync for trusted devices
- **QR Pairing**: PIN-based PAKE pairing with device trust levels
- **Resumable Transfers**: Chunked, resumable upload/download with integrity verification
- **Secure by Default**: TLS 1.3 (QUIC), Ed25519 identity, SPAKE2 pairing
- **Searchable History**: SQLite + FTS5 for full-text history search

## Tech Stack

| Component | Technology |
|-----------|------------|
| Transport | QUIC (quinn) |
| Protocol | Protocol Buffers |
| Security | TLS 1.3, SPAKE2, Ed25519 |
| Desktop | Tauri + React |
| Mobile | Kotlin + Jetpack Compose |
| Storage | sled (hot), SQLite + FTS5 (history) |

## License

MIT OR Apache-2.0