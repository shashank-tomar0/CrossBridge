# CrossBridge — Project Status

_Last updated: 2026-08-17_

CrossBridge is being rebuilt from a scaffold into a real, usable product. This document is the honest source of truth for what works today versus what's planned.

> A previous version of this file described the project as "✅ COMPLETE / production-quality." That was inaccurate — the networking was stubbed and both UIs were mocked. This rewrite corrects the record.

## Direction (decided)

- **Reach:** LAN *and* internet from v1, via iroh (direct connections + relay fallback).
- **Apps:** one Tauri v2 codebase → desktop + Android. The separate Kotlin app is being retired.
- **Networking:** adopt [iroh](https://github.com/n0-computer/iroh) (QUIC, NAT traversal, dial-by-public-key) instead of a hand-rolled protocol.
- **v1 scope:** file transfer only. Text / clipboard / notifications come later.

## What actually works today

- Rust workspace and module layout.
- Ed25519 device-identity generation + fingerprint (`crates/core/src/crypto.rs`).
- Protobuf framing helpers and a coherent control-message schema (`proto/crossbridge.proto`).
- Desktop and Android UIs exist as **visual shells only** — mocked data, no real transfers.

## What is stubbed / not real (being replaced)

| Area | Reality today |
|------|---------------|
| Discovery | `discovery.rs::start()` is a no-op — no socket is opened |
| Pairing | plaintext PIN string compare, not a real key exchange |
| Transport | plain TCP, loads whole files into RAM, no TLS/QUIC |
| Transfer | `send_file` returns success without sending; `receive_data` returns empty |
| Storage | opens DBs but nothing is written; no FTS5 |
| Desktop UI | runs entirely on a mock layer (`desktop/src/api.ts`) |
| Android | standalone mock UI, hardcoded devices, not linked to the core |

## Known environment issue

The machine's default Rust toolchain is `stable-x86_64-pc-windows-gnu` with a 32-bit `mingw32` gcc (6.3.0), which **cannot compile the 64-bit C crypto dependencies** (`ring` fails with "64-bit mode not compiled in"). Fix: switch to the MSVC toolchain (`rustup default stable-msvc`) with the installed Visual Studio C++ Build Tools.

## Roadmap

### Phase 0 — Unblock & baseline
- [x] Diagnose toolchain (MSVC path confirmed viable)
- [x] Fix `storage.rs` syntax error
- [x] Honest docs (this file + `README.md`)
- [ ] Switch to MSVC toolchain; green baseline build

### Phase 1 — Core on iroh (headless)
- [ ] `identity` · `node` · `pairing` · `protocol` · `transfer` · `history`
- [ ] send → accept → fetch → BLAKE3-verify roundtrip
- [ ] CLI proof: file transfer same-LAN **and** cross-network (relay); mismatch + rejection paths tested

### Phase 2 — Desktop (Tauri v2)
- [ ] migrate `desktop/` → `app/` on Tauri v2; delete mocks; wire real commands
- [ ] UI: device list, QR pairing, send, incoming-offer prompt, live progress, history

### Phase 3 — Android (Tauri v2 mobile)
- [ ] same codebase on Android; file pick/save; share-sheet receive

### Phase 4 — Hardening & release
- [ ] trust UX, identity in OS keystore, CI, installers + signed APK, accurate protocol/security docs
