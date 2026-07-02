# Changelog

## [0.1.0] - 2026-07-02

### Added
- Initial protocol specification (PROTOCOL.md)
- Device discovery via mDNS/UDP multicast
- QR-based pairing with PIN verification
- TCP-based file transfer with checksum verification
- Cross-platform Rust core library
- Desktop app (Tauri + React)
- Android app (Kotlin + Jetpack Compose)
- Trust levels (Unknown, Paired, Trusted, Favorite)
- SQLite-backed transfer history
- Comprehensive test suite

### Technical Highlights
- Custom wire protocol with Protocol Buffers
- Ed25519 device identity
- SHA-256 checksum verification
- Chunked file transfer
- Async/await throughout

### Known Limitations
- Uses TCP instead of QUIC (planned for v0.2.0)
- PAKE2 simplified for demo (full implementation planned)
- WebRTC fallback not yet implemented
- iOS support not yet started