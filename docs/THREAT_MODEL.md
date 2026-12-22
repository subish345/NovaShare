# Threat model

## Security objectives

- Only explicitly trusted devices can share or control a device.
- File content and its decryption keys remain unavailable to the relay.
- Remote access is visible, revocable, and independent of sharing permission.
- Transfers reject tampering, replay, unsafe paths, and unexpected overwrites.
- Platform permissions are requested and enforced by the OS.

## Threats and required mitigations

| Threat | Required mitigation |
| --- | --- |
| Account takeover | Device-level authorization, short-lived sessions, device review and revocation |
| Unauthorized enrollment | Explicit pairing, safety-number verification, owner approval, least privilege |
| Man-in-the-middle or downgrade | Mutual device authentication, authenticated transport, strict version negotiation |
| Malicious relay | End-to-end encryption; relay sees ciphertext and routing metadata only |
| Replay/reordering | Unique nonces, sequence numbers, expiry, transfer/session identifiers |
| Lost or stolen device | OS-protected keys, local lock, revocation, key rotation and recovery procedure |
| Malicious file or path | Manifest validation, safe path normalization, no blind overwrite, bounded resource use |
| Remote-control abuse | Host consent, visible active state, capability scoping, emergency disconnect, no stealth mode |
| Compromised update/supply chain | Signed releases, dependency review, audit/deny tooling, secure update and rollback policy |
| Network scanning/spoofed discovery | Treat discovery as untrusted; authenticate before accepting payloads |

## Remote-access policy

Attended mode requires local approval for each session. Unattended mode is disabled by default, requires explicit enrollment, and must be independently revocable. Sharing permission never implies remote-control permission. Do not bypass OS consent or privilege prompts.

## Review boundary

The current document defines requirements, not a proven cryptographic protocol. Before production, review the protocol, key lifecycle, update channel, threat mitigations, and abuse cases independently. Fuzz untrusted parsers and test revocation/recovery as part of later engineering milestones.
