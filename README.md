# CrossBridge

Secure, direct device-to-device file transfer. No cloud, no accounts — files go straight from one device to another, end-to-end encrypted, whether the devices are on the same Wi-Fi or on opposite sides of the internet.

> **Status: active rebuild (August 2026).** The initial commit was a scaffold — mocked UIs and stubbed networking. CrossBridge is being rebuilt on a proven stack: a Rust core over [iroh](https://github.com/n0-computer/iroh) (QUIC + NAT traversal) with a [Tauri v2](https://v2.tauri.app) app for desktop and Android. See [PROJECT_STATUS.md](PROJECT_STATUS.md) for exactly what works today vs. what's planned. **v1 scope: file transfer only.**

## How it works

- **Identity** — each device holds a persistent Ed25519 key. Its public key *is* its network address (an iroh `NodeId`), so every connection is authenticated and encrypted (QUIC / TLS 1.3), pinned to that exact key.
- **Pairing** — scan or paste a QR "ticket" carrying a device's NodeId to trust it (trust-on-first-use). A short fingerprint is shown for out-of-band verification.
- **Reach** — iroh discovers peers on the LAN (mDNS) and across the internet (DNS-based discovery), connecting directly via NAT hole-punching where possible and falling back to an encrypted relay otherwise.
- **Transfer** — files move as content-addressed, BLAKE3-verified, resumable blobs (iroh-blobs). Corruption is detected and interrupted transfers resume.

## Architecture

```
CrossBridge/
├── crates/core/   # Rust core: identity, node (iroh), pairing, transfer, history
├── app/           # Tauri v2 app — one React + Rust codebase → desktop + Android
├── proto/         # transfer control-message definitions
└── docs/          # protocol & security model
```

## Tech stack

| Component | Technology |
|-----------|------------|
| Transport & discovery | iroh (QUIC, NAT traversal, relays) |
| Identity | Ed25519 (iroh `NodeId`) |
| Integrity | BLAKE3 (via iroh-blobs) |
| File transfer | iroh-blobs (content-addressed, resumable) |
| App shell | Tauri v2 + React (desktop + Android) |
| Storage | SQLite (transfer history) |

## Build

### Prerequisites
- **Rust (stable).** On **Windows use the MSVC toolchain** — `rustup default stable-msvc` — with the Visual Studio C++ Build Tools installed. The legacy `mingw32` gcc cannot build the crypto dependencies.
- **Node.js 18+** (developed on Node 24).
- **Android:** Android SDK + NDK (see the Tauri v2 mobile guide).

### Desktop
```bash
cd app
npm install
npm run tauri dev
```

### Android
```bash
cd app
npm run tauri android init   # first time only
npm run tauri android dev
```

## Roadmap

- [ ] **Phase 1** — Rust core on iroh (identity, pairing, transfer) + CLI proof
- [ ] **Phase 2** — Desktop app (Tauri v2): QR pairing, send/receive, progress, history
- [ ] **Phase 3** — Android app (same codebase) + share-sheet receive
- [ ] **Phase 4** — hardening, CI, packaged installers + signed APK
- _Later (post-v1):_ text / clipboard sync, notification mirroring

## License

MIT OR Apache-2.0
