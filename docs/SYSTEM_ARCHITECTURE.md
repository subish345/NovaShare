# System architecture

This document expands sections 2–4 of the [formal specification](../NOVA_Architecture_Specification_v1.0.md).

## Components

### Device application

- Tauri 2 is the current desktop shell decision. Keep UI code thin; the Rust core owns identity, authorization, transfer state, and network policy.
- Native adapters bridge supported share extensions, file-manager actions, screen capture, input, key stores, and platform packaging.
- SQLite stores local settings and transfer metadata, never plaintext encryption keys.

### Self-hosted services

- Identity/API maps optional OIDC authentication to a non-secret NOVA account ID.
- Device registry stores device public keys, status, and revocation metadata.
- Signaling coordinates online presence and connection negotiation.
- STUN/TURN or equivalent service supports NAT traversal and relay fallback.
- Relay forwards ciphertext. Signed update metadata helps clients enforce release policy.

Use PostgreSQL for durable account/device records. Redis is optional for ephemeral presence and rate limits. Keep services independently deployable without starting with a large microservice fleet.

## Trust boundaries

1. The account provider authenticates an account but does not authorize devices.
2. Pairing and device keys establish trust between endpoints.
3. LAN discovery and signaling are untrusted routing hints.
4. The data path is end-to-end protected; relays do not see plaintext or content keys.
5. Remote-control grants are independent from sharing grants.

```mermaid
flowchart LR
  subgraph Device_A[Trusted device A]
    AUI[Tauri shell]
    ACore[Rust core]
    AUI --> ACore
  end
  subgraph Device_B[Trusted device B]
    BUI[Tauri shell]
    BCore[Rust core]
    BUI --> BCore
  end
  subgraph SelfHosted[Self-hosted NOVA infrastructure]
    Identity[Identity API]
    Registry[Device registry]
    Signal[Signaling]
    Relay[Ciphertext relay]
  end
  ACore -->|OIDC session and device metadata| Identity
  Identity --> Registry
  ACore -->|Connection candidates| Signal
  BCore -->|Connection candidates| Signal
  ACore -->|Direct encrypted stream when possible| BCore
  ACore -.->|Ciphertext fallback| Relay
  Relay -.->|Ciphertext fallback| BCore
```

## Deployment modes

- Nearby transfer can use a direct authenticated LAN path without a server.
- Remote connections use self-hosted signaling and attempt direct connectivity first.
- A self-hosted relay forwards encrypted data when NAT or network policy blocks direct paths.
- Personal and organization deployments use the same service contracts.

Do not initialize PostgreSQL or expose service ports until schemas, local configuration, certificates, and deployment boundaries are specified.
