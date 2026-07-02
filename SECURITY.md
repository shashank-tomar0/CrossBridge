# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Threat Model

### Assets
- User data (files, clipboard content, text messages)
- Device identity (public/private keypairs)
- Paired device trust relationships

### Threats
1. **Unauthorized device pairing**
   - Mitigation: SPAKE2 pairing with 6-digit PIN. Brute force protection via exponential backoff.

2. **Man-in-the-middle on local network**
   - Mitigation: All transfers over TLS 1.3 (QUIC). Device fingerprint verification via QR code.

3. **Malicious file transfer**
   - Mitigation: Trust levels control auto-accept. Maximum file size limits per trust level.

4. **Clipboard eavesdropping**
   - Mitigation: Clipboard sync requires FAVORITE trust level. Encrypted in transit.

5. **Replay attacks**
   - Mitigation: Nonce in each transfer session. Session tokens expire after 5 minutes.

6. **Denial of service**
   - Mitigation: Rate limiting on pairing attempts. Connection limits per peer.

## Reporting a Vulnerability

Please do not open public issues for security vulnerabilities. Instead, email security@crossbridge.dev with details.

We will respond within 48 hours and work toward a coordinated disclosure.