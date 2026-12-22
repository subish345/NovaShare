# Device identity and pairing

## Account identity

Every account receives a random, non-secret NOVA ID. Optional Google sign-in uses OpenID Connect Authorization Code with PKCE and maps the external subject to the NOVA ID. Email is a login/contact attribute, never the cryptographic identity. The identity service must not receive device private keys.

The `nova-identity` crate currently provides opaque `AccountId` and `DeviceId` value types. They reject empty values and preserve all other input verbatim. They do not define a wire encoding, normalization, ID-generation method, authentication, or authorization policy.

## Device identity

Each installation creates an identity signing key pair and a separate key-agreement key pair. Keep private keys in an OS-protected store where available. Publish only public keys and signed device metadata to the registry. Do not derive device trust from a username, email, QR code, or account ID alone.

## Pairing requirements

1. The new device creates its keys locally.
2. A trusted device initiates or approves a pairing request.
3. Pairing uses a short-lived QR/code and an authenticated key-verification ceremony.
4. Both devices show a comparable fingerprint/safety number.
5. The owner confirms the intended device on a trusted endpoint.
6. The new device receives only the minimum permissions it needs.
7. The registry records public keys, device status, and key version.
8. Revocation causes future authorization checks to reject the device.

## Lifecycle and open decisions

Specify creation, storage, rotation, backup, recovery, revocation, and destruction for each key class. Candidate key storage includes Windows CNG/DPAPI, macOS Keychain, Linux Secret Service/KWallet, iOS Keychain, and Android Keystore. The encrypted backup/recovery protocol remains open and must not silently provide server access to private keys.

Sharing grants and remote-control grants are separate scopes. Define how revocations propagate to devices that are offline before finalizing sessions.
