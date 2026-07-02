# CrossBridge Demo Script

## Setup (5 minutes)

1. Start desktop app:
   ```bash
   cd desktop
   npm install
   npm run tauri dev
   ```

2. Open Android app in Android Studio and run on device

3. Ensure both devices are on same WiFi network

## Demo Flow (15 minutes)

### 1. Introduction (2 min)
- Show problem: "This is how I used to transfer files to myself..." (open Gmail/WhatsApp Web)
- "CrossBridge is a secure, local-first P2P sharing solution"
- Mention key tech: QUIC, Protobuf, Ed25519, SPAKE2

### 2. Device Discovery (3 min)
- Click "Scan" on both devices
- Watch devices appear in list
- Explain: "This uses mDNS multicast over UDP port 53315"
- Show device fingerprint for verification

### 3. QR Pairing (3 min)
- Click "Show QR" on desktop
- Scan with Android app
- Explain PAKE: "The PIN never leaves your device"
- Show trust levels: Unknown → Paired → Trusted → Favorite

### 4. File Transfer (4 min)
- Select target device
- Drag and drop a file or click "browse"
- Show progress bar
- Check received file on Android
- Mention: chunking, resume, checksum verification

### 5. Advanced Features (3 min)
- Show transfer history
- Demonstrate clipboard sync (if time permits)
- Show SECURITY.md: "Here's our threat model"
- Run benchmarks: `cargo bench`

### 6. Architecture Deep Dive (5 min, if asked)
- Show protocol diagram from PROTOCOL.md
- Explain state machines
- Discuss why QUIC vs HTTP
- Show test suite

## Talking Points for Professor

### Technical Highlights
1. **Custom Protocol Design** - Not just REST API calls, but a formal wire protocol
2. **Security-First** - TLS 1.3, device fingerprinting, trust levels, PAKE pairing
3. **Systems Thinking** - Layered architecture, state machines, error handling
4. **Performance** - Chunked transfers, resumable downloads, parallel streams
5. **Cross-Platform** - Shared Rust core compiles to desktop + mobile

### What Makes It Different
- Local-first (no cloud dependency)
- Forward-secure encryption
- Granular trust model
- Production-quality error handling
- Comprehensive test suite (planned)

## Potential Questions & Answers

**Q: Why not just use Bluetooth?**
A: Bluetooth is slow (2-3 Mbps), has range issues, and requires pairing. CrossBridge uses WiFi (up to 1 Gbps) and discovers automatically.

**Q: What if devices aren't on the same network?**
A: Future version supports WebRTC fallback and relay server. Current MVP requires same LAN/hotspot.

**Q: How do you prevent unauthorized access?**
A: Four layers: (1) mDiscovery only broadcasts metadata, (2) PAKE requires PIN, (3) TLS 1.3 encrypts transfer, (4) trust levels control what auto-accepts.

## Demo Checklist

- [ ] Desktop app launches without errors
- [ ] Android app installs and runs
- [ ] Both apps can see each other
- [ ] QR pairing works
- [ ] File transfer completes successfully
- [ ] Progress bar updates correctly
- [ ] History shows completed transfer
- [ ] Can run `cargo test` without failures