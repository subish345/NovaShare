# NOVA — Antigravity handoff

## Workspace

Use `/home/subish-loq/Downloads/NovaShare` as the source of truth. Keep the unrelated `Ronna-Technology-website` project separate.

## Current implementation

- The approved architecture is recorded in `NOVA_Architecture_Specification_v1.0.md` and the focused documents under `docs/`.
- `apps/nova-desktop` contains NovaShare 0.1, built with Tauri 2, Rust, Vite, and plain JavaScript/CSS.
- A sender can select one file, start a temporary local-network HTTPS share, and copy an invite. A receiver can paste the invite, select a save location, and download the file. The invite expires after 15 minutes and permits one download attempt. The receiver checks file size and SHA-256 before saving.
- Android uses the native document picker and content URI filesystem bridge. An ARM64 debug APK was installed and launched successfully on the connected Redmi Note 7 Pro running Android 10 after correcting the PNG icons to 8-bit RGBA.
- Linux release building produces Debian, RPM, and AppImage packages. Windows MSI and NSIS installers are built by GitHub Actions on Windows runners.
- `.github/workflows/release.yml` builds Linux, Windows, and Android assets on pushes to `main`, pull requests, and manual runs. Pushing a matching `v*` tag publishes a GitHub Release with public downloads. See the README for release steps.
- Android downloads are debug-signed sideload APKs. Windows installers are unsigned. There is no in-app auto-update yet and no production Android signing key.
- The application binds a temporary listener to all IPv4 interfaces while a share is active. Invites contain a bearer secret and certificate; pass them only to the intended recipient over a trusted channel. The protocol has not received a security review and is not a production-security claim.
- Identity types and NOVA architecture documents remain scaffolding; there is no account login, pairing, automatic discovery, relay, multi-file transfer, or remote-control feature in this app.

## Build locally

From `apps/nova-desktop`:

```bash
npm ci
npm run tauri dev
npm run tauri build
npm run tauri android build -- --debug --apk --target aarch64
```

The Android Gradle project is under `apps/nova-desktop/src-tauri/gen/android`. Build output, local SDK paths, `node_modules`, Vite output, and Rust `target/` are ignored by Git.

## Next work

1. Verify the first GitHub Actions run and publish `v0.1.0`; resolve any runner-only build issues.
2. Run an end-to-end send/receive transfer between Android and desktop on a trusted Wi-Fi network, including save and failure cases.
3. Configure and protect a persistent Android release keystore before shipping production APKs or Play Store bundles. Consider code signing for Windows.
4. Add an in-app updater only after choosing a stable Tauri updater signing key and documenting its lifecycle.
5. Review the LAN transfer protocol and permission model before claiming production security.
6. Continue the identity, pairing, server, and remote-access architecture work in the design documents.

## Resume

Read `README.md`, this file, and `NOVA_Architecture_Specification_v1.0.md`. The source conversation is the [NOVA Share ChatGPT project](https://chatgpt.com/g/g-p-6b2a38c9cf0881918ddf2c3999df17d5-nova-share/project).
