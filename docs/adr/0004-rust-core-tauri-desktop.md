# ADR 0004: Rust core and Tauri 2 desktop shell

**Status:** Accepted

Use Rust for security-sensitive logic and networking. Use Tauri 2 as the desktop shell with a thin UI layer. Add native platform adapters where required for sharing, permissions, capture/input, key storage, or packaging. Keep protocol crates independent of the UI.
