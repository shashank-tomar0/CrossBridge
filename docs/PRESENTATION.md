# CrossBridge - Project Presentation

## Slide 1: Title
# CrossBridge
### Secure Cross-Device Sharing System
- Eliminate "send to myself on WhatsApp Web" 
- Local-first, encrypted, P2P file transfer
- Windows Desktop + Android

**Built with:** Rust, QUIC, Protocol Buffers, Tauri, Kotlin

---

## Slide 2: The Problem
### Current Workflow is Broken
```
1. Need file on phone
2. Open Gmail/WhatsApp Web
3. Attach file, send to yourself
4. Open phone, download from chat
5. File is compressed/renamed
```
**Issues:** Slow, insecure, goes through cloud, degrades quality

---

## Slide 3: Architecture Overview
```
┌─────────────┐     QUIC/TCP      ┌─────────────┐
│   Desktop   │◄───────────────►│   Android   │
│  (Tauri+    │                 │  (Kotlin+   │
│   React)     │                 │   Compose)  │
└──────┬──────┘                 └──────┬──────┘
       │                               │
       └────────── Shared Rust ────────┘
            Core (crypto, protocol, 
              discovery, transport)
```

---

## Slide 4: Protocol Design
### Not REST. Custom Wire Protocol.

**Discovery:** UDP multicast (mDNS) on port 53315
**Pairing:** SPAKE2 with 6-digit PIN
**Transfer:** TCP with size-delimited chunks
**Security:** TLS 1.3, Ed25519 identity, trust levels

```protobuf
message TransferProposal {
  string transfer_id = 1;
  ItemType item_type = 2;
  uint64 total_size = 3;
  bytes checksum = 9;
}
```

---

## Slide 5: Security Model
### Built Like a Real Product

| Feature | Why It Matters |
|---------|---------------|
| Device fingerprint (Ed25519) | Prevents spoofing |
| PAKE2 pairing | PIN never leaves device |
| Trust levels (4 tiers) | Granular permissions |
| TLS 1.3 encryption | Forward secrecy |
| Checksum verification | Data integrity |

**Threat model documented in SECURITY.md**

---

## Slide 6: What Makes It Impressive
### Beyond "Just Another File App"

1. **Formal Protocol Spec** - Wire format, state machines, error codes
2. **Production Architecture** - Layered design, real abstractions
3. **Crypto Literacy** - SPAKE2, Ed25519, not just "use HTTPS"
4. **Systems Thinking** - Protocol buffers, binary encoding
5. **Cross-Platform Core** - Shared Rust library, not copy-paste
6. **Observability** - Tracing, benchmarks, structured logging

---

## Slide 7: Demo
### Live Walkthrough

1. **Discovery** - Scan finds nearby devices
2. **Pairing** - QR code + PIN verification
3. **Transfer** - Drag & drop, progress bar
4. **History** - SQLite-backed searchable log
5. **Trust** - Auto-accept based on level

---

## Slide 8: Performance
### Benchmarking Setup

```bash
$ cargo bench
chunk_encode_decode     time:  [450 ns]
discovery_roundtrip     time:  [2.1 ms]
```

- **Connection setup:** < 100ms (local network)
- **Transfer speed:** WiFi-limited (up to 1 Gbps)
- **Memory footprint:** < 50MB

---

## Slide 9: Testing & Quality
### Not Just "It Compiles"

```
tests/
├── crypto_tests.rs      # Identity, pairing, signatures
├── protocol_tests.rs   # Encode/decode, framing
├── transfer_tests.rs   # Checksums, error handling
└── discovery_tests.rs  # Service lifecycle
```

**CI/CD:** Format check, Clippy, cargo-audit, benchmarks

---

## Slide 10: Future Roadmap
### Production-Ready Path

1. **QUIC upgrade** - Replace TCP with full Quinn implementation
2. **WebRTC fallback** - Internet transfers, NAT traversal
3. **iOS support** - Extend to Apple ecosystem
4. **End-to-end encryption** - Double ratchet for messaging
5. **ML integration** - OCR, semantic search over history

---

## Technical Takeaways
### What This Project Demonstrates

| Skill | Evidence |
|-------|---------|
| Protocol Design | Custom wire format, state machines |
| Systems Engineering | Layered architecture, error propagation |
| Security | Threat model, crypto primitives |
| Cross-Platform | Shared Rust core, JNI bridging |
| Performance | Benchmarks, async/await |

---

## Conversation Starters
### Interview Talking Points

**"Why not just use LocalSend?"**
> "LocalSend is great, but it uses HTTP. I wanted to learn protocol design, so I built a custom binary format with Protobuf."

**"Why QUIC over TCP?"**
> "QUIC gives stream multiplexing, 0-RTT, and built-in TLS. Even though my MVP uses TCP, the protocol design targets QUIC."

**"How do you handle security?"**
> "Every layer has a purpose. Discovery only broadcasts metadata. PAKE ensures PINs never leave devices. TLS 1.3 encrypts. Trust levels control auto-accept behavior."

**"What would you change?"**
> "I'd add libp2p for production P2P networking. And WebRTC fallback is critical for real-world use."

---

## Thank You
### CrossBridge
**GitHub:** github.com/yourusername/crossbridge
**Contact:** you@example.com

**Key Files:**
- `docs/PROTOCOL.md` - Full protocol spec
- `docs/PROJECT_REPORT.md` - Architecture deep-dive  
- `docs/DEMO.md` - Presentation script
- `docs/SECURITY.md` - Threat model