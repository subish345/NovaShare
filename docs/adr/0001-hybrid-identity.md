# ADR 0001: Hybrid NOVA identity

**Status:** Accepted

Use a random, non-secret NOVA account ID and optional Google OIDC sign-in. Every device has its own cryptographic identity and must be paired. Account authentication does not grant device authorization. Private device keys stay on endpoints.
