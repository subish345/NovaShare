# Network protocol

## Paths

### Nearby LAN

- Discover peers with mDNS/DNS-SD.
- Treat discovery data as an untrusted hint, not authentication.
- Authenticate the peer with device identity, then establish an encrypted direct connection.
- Transfer without cloud infrastructure.

### Direct internet

- Use signaling to exchange candidates.
- Try IPv6 and reachable endpoints, ICE-style connectivity checks, and STUN.
- Attempt supported NAT traversal methods.
- Bind the transport to authenticated device identities.

### Relay

- Use TURN or a reviewed NOVA relay if direct connectivity fails.
- Forward opaque encrypted streams; do not persist files by default.
- Enforce expiry, quotas, rate limits, abuse controls, and connection limits.

## Transport boundary

HTTP is an application protocol, not a network path. HTTPS can run over Wi-Fi, Ethernet, or mobile data. QUIC/TLS and WebRTC data channels are candidates for data connectivity; evaluate NAT traversal and fallback behavior before selecting. Use maintained transport implementations and do not create a bespoke cryptographic wire protocol.

## Control plane

Account/device APIs use authenticated HTTPS. Signaling exchanges connection metadata, not file content or private keys. The relay must not receive content-decryption keys. Do not open ports or initialize services until deployment configuration, certificates, and firewall rules are designed.

## Decisions still open

- QUIC versus WebRTC data channels for internet transport.
- TURN interoperability versus a purpose-built relay.
- Session protocol, authentication binding, version negotiation, and offline revocation behavior.
