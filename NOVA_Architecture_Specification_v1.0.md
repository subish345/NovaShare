# NOVA — Formal Architecture Specification

**Version:** 1.0  
**Status:** Frozen architecture baseline  
**Primary development platform:** Fedora Linux  
**Product:** Cross-platform private device ecosystem for secure sharing and authorized remote access

## 1. Frozen decisions

| Area | Decision |
| --- | --- |
| Account identity | Hybrid NOVA ID with optional Google OpenID Connect sign-in |
| Device identity | Independent cryptographic identity per installation; not derived from email |
| Infrastructure | Self-hosted control plane and relay; nearby LAN mode works without it |
| Remote access | Attended access plus explicitly configured unattended access |
| Core language | Rust |
| Desktop shell | Tauri 2 with a thin UI layer and native adapters where required |
| Platforms | Linux, Windows, macOS, iOS, Android |
| Android scope | Sharing client; not a general-purpose remote-control host in the initial scope |
| Security | Zero-trust device authorization, end-to-end encrypted content, visible remote sessions |

Google sign-in can authenticate an account. It does not authorize a device. Device keys and explicit pairing establish device trust.

## 2. Product scope

NOVA has five connected capabilities:

1. **Share:** files, folders, text, links, images, clipboard payloads, progress, history, cancellation, and resumable transfers.
2. **Connect:** nearby discovery, explicit pairing, trusted-device inventory, and revocation.
3. **Remote:** authorized screen viewing, keyboard and mouse input where the OS permits it, clipboard, and file exchange.
4. **Security:** account and device identity, authorization policy, key lifecycle, audit events, and signed updates.
5. **Integration:** supported OS share targets, file-manager actions, context menus, system tray, and shortcuts.

Capabilities vary by OS. The clients must show those differences and degrade gracefully. No platform can promise access to every app or unrestricted background control.

## 3. Architecture principles

- Rust owns security-sensitive domain logic and networking.
- Native adapters may use Swift, Kotlin, C/C++, C#, or OS-specific packaging where required.
- Account authentication and device authorization are separate.
- Servers coordinate connections and forward ciphertext; they never receive file plaintext or content keys.
- Nearby LAN sharing works without cloud services.
- Internet connectivity attempts direct paths before using a relay.
- Remote-control permission is separate from file-sharing permission.
- Use maintained libraries and reviewed protocols. Do not invent cryptographic algorithms or a wire protocol.
- Threat modeling and security tests precede feature expansion.

## 4. System architecture

### Client

The desktop/mobile shell hosts platform UI and permissions. Rust libraries implement identity, trust, networking, transfer state, storage interfaces, and policy. Local metadata/history uses SQLite. Device secrets use OS-protected storage where available.

### Self-hosted infrastructure

Start with a small number of deployable services:

- **Identity/API:** account sessions and NOVA ID mapping.
- **Device registry:** public device keys, status, and revocation metadata.
- **Signaling:** presence and connection negotiation.
- **Connectivity:** STUN/TURN or equivalent coordination.
- **Relay:** forwards opaque encrypted streams and avoids durable file storage by default.
- **Update metadata:** signed release metadata and minimum supported versions.

PostgreSQL stores account and device metadata. Redis is optional for ephemeral presence, rate limits, and coordination. A personal deployment can serve one user or family; an organization can run its own infrastructure. LAN sharing does not depend on either deployment.

## 5. Identity and trust

Every user receives a random, non-secret NOVA account identifier. Optional Google sign-in uses OIDC Authorization Code with PKCE; email is not a cryptographic identity. Each installation creates an identity signing key and a separate key-agreement key. Private keys stay on the device; the registry stores public keys and signed metadata.

Pairing uses a short-lived QR/code, mutual authentication, a comparable safety number, owner approval, and least-privilege grants. Revocation prevents future sessions from accepting the device. Recovery must not silently give the server access to private keys.

## 6. Security and cryptography

Candidate primitives for protocol evaluation include Ed25519, X25519, HKDF-SHA-256, ChaCha20-Poly1305 or XChaCha20-Poly1305 with a reviewed nonce strategy, Argon2id when password-derived secrets are needed, and TLS 1.3. These are candidates, not a protocol. Select maintained libraries and obtain independent protocol/security review before production.

Generate fresh per-transfer content keys, encrypt before data leaves the sender, authenticate manifests and chunks, verify final size and content hash, reject replay and expiry violations, and protect against unsafe destination paths. Keep plaintext and keys out of ordinary logs. See [THREAT_MODEL.md](docs/THREAT_MODEL.md), [DEVICE_IDENTITY.md](docs/DEVICE_IDENTITY.md), and [FILE_TRANSFER.md](docs/FILE_TRANSFER.md).

## 7. Connectivity

1. **LAN:** mDNS/DNS-SD discovery is only a hint. Authenticate peers using device keys, then transfer directly over an encrypted connection. No cloud dependency is required.
2. **Direct internet:** use signaling, IPv6/reachable endpoints, ICE-style checks and STUN; attempt supported NAT traversal, then authenticate the peer cryptographically.
3. **Relay:** when direct connectivity fails, forward opaque encrypted traffic through TURN or a reviewed relay service. Apply expiry, quotas, and abuse controls; do not store user files by default.

HTTPS is an application protocol that can run over Wi-Fi, Ethernet, or mobile data. Evaluate QUIC against WebRTC data channels and select TURN versus a purpose-built relay after interoperability and operational requirements are documented. See [NETWORK_PROTOCOL.md](docs/NETWORK_PROTOCOL.md).

## 8. Remote access

Attended access requires local host approval and selected capabilities. Unattended access is off by default and requires explicit local enrollment, strong device authentication, visible notifications, revocation, and emergency disable. A visible active-session indicator and immediate disconnect are mandatory. Remote terminal access requires explicit authorization. Never provide stealth access or bypass OS permission prompts. See [REMOTE_CONTROL.md](docs/REMOTE_CONTROL.md).

## 9. Native integration and platform limits

Implement the supported extension point per OS: Dolphin action for KDE, Nautilus extension or desktop action for GNOME, Explorer context/share integration for Windows, Finder Quick Action and Share extension for macOS, Share Extension for iOS, and Android Sharesheet for Android. Fallbacks include drag-and-drop, in-app sharing, CLI, and a local authenticated API.

iOS is not a general-purpose unattended remote desktop host. Android is a sharing client in the initial scope. macOS requires user-granted screen-recording/accessibility permissions; Linux behavior differs across X11, Wayland, and desktop environments; Windows needs a least-privilege service/session model. See [PLATFORM_SUPPORT.md](docs/PLATFORM_SUPPORT.md).

## 10. Repository layout

```text
apps/       desktop, mobile, cli
crates/     core, identity, trust, crypto, discovery, connectivity,
            transport, transfer, remote, permissions, storage, protocol
native/     linux, windows, macos, ios, android adapters
servers/    identity, signaling, relay
deploy/     containers and self-host configuration
docs/       architecture, security, protocol, deployment documents
tests/      integration, security, networking, cross-platform
```

Use a Cargo workspace with explicit crate boundaries. Add members incrementally after APIs are documented. Protocol types must not depend on UI code. Commit `Cargo.lock` for applications and server binaries.

## 11. Fedora development baseline

Use rustup-managed stable Rust, Cargo, rustfmt, Clippy, rust-analyzer, Git, C/C++ build tools, CMake, OpenSSL/SQLite development headers, PostgreSQL tools, and Podman. `docs/FEDORA_SETUP.md` records the checked machine state and setup commands. Do not initialize a database or open server ports until service configuration is ready.

## 12. Engineering milestones

1. Architecture records, threat model, and protocol boundaries.
2. Pinned Rust workspace, CI, linting, and test infrastructure.
3. Device identity and local pairing.
4. Authenticated LAN discovery and transfer.
5. Integrity, resume, and hostile-file handling.
6. Self-hosted identity, signaling, and relay services.
7. Direct internet connectivity and relay fallback.
8. Native integrations per platform.
9. Attended remote sessions.
10. Unattended access with strict enrollment and revocation.
11. Mobile sharing clients and platform adapters.
12. Independent security review and production release.

## 13. Open implementation decisions

- Reviewed device/session protocol and key recovery/backup.
- QUIC versus WebRTC data channels; TURN interoperability versus custom relay.
- Linux Wayland/X11 support matrix and Windows service/session separation.
- Exact iOS/Android capability boundaries and self-hosted deployment topology.

These do not change the frozen identity, infrastructure, or remote-access decisions. Resolve them before protocol implementation.
