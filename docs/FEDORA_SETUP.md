# Fedora development setup

## Machine state checked

- Fedora 45 KDE workstation.
- Rust 1.100.1, Cargo 1.100.1, rustup 1.29.4, Git 2.56.1, and Podman 6.2.1 are present.
- GCC, `gcc-c++`, OpenSSL development headers, SQLite development headers, CMake 4.3.0, Wget2 2.3.0 (`wget` command), and PostgreSQL client/server 18.3 are present.
- The pinned Rust 1.100.1 toolchain includes `rustfmt`, Clippy, and rust-analyzer.
- `cargo-nextest` 0.9.154, `cargo-audit` 0.23.0, and `cargo-deny` 0.22.3 are installed.
- PostgreSQL has not been initialized or started; no database or network port is active for NOVA.

## User-level Rust setup

The project pins the toolchain in `rust-toolchain.toml`. On a host terminal with network access, run:

```bash
rustup component add rustfmt clippy rust-analyzer
cargo install cargo-nextest
cargo install cargo-audit
cargo install cargo-deny
```

## Host packages

The required build and PostgreSQL client/server packages are installed. Keep PostgreSQL stopped until the deployment and local database configuration are designed. Do not expose any server ports yet.

## Environment checks

```bash
rustc --version
cargo --version
rustup show
rustfmt --version
cargo clippy --version
git --version
podman --version
psql --version
```
