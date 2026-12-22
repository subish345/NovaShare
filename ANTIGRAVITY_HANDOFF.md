# NOVA — Antigravity handoff

## Workspace

Use `/home/subish-loq/Downloads/NovaShare` as the source of truth. Keep the unrelated `Ronna-Technology-website` project separate.

## Current implementation

- The approved architecture is recorded in `NOVA_Architecture_Specification_v1.0.md` and the focused documents under `docs/`.
- `apps/nova-desktop` contains NovaShare 0.1.1, built with Tauri 2, Rust, Vite, and plain JavaScript/CSS.
- A sender can select one file, start a temporary local-network HTTPS share, and copy an invite. A receiver can paste the invite, download and verify the file, then select a save location. This ordering prevents failed network transfers from leaving empty files in Android Downloads. The invite expires after 15 minutes and permits one download attempt. The receiver checks file size and SHA-256 before saving.
- The app icon now uses the supplied transparent purple NovaShare mark on a white launcher tile. Tauri icon outputs are under `apps/nova-desktop/src-tauri/icons`; Android resources are also refreshed under `apps/nova-desktop/src-tauri/gen/android/app/src/main/res`.
- Android uses the native document picker and content URI filesystem bridge. An ARM64 debug APK was installed and launched successfully on the connected Redmi Note 7 Pro running Android 10.
- Linux release building produces Debian, RPM, and AppImage packages. Windows MSI and NSIS installers are built by GitHub Actions on Windows runners.
- `.github/workflows/release.yml` builds Linux, Windows, and Android assets on pushes to `main`, pull requests, and manual runs. Pushing a matching `v*` tag publishes a GitHub Release with public downloads. Version 0.1.0 is the existing release; the current work is prepared as 0.1.1. See the README for release steps.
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

## Verification completed on 2026-12-22

- `cargo test --manifest-path apps/nova-desktop/src-tauri/Cargo.toml` passed.
- `npm --prefix apps/nova-desktop run build` passed.
- The updated ARM64 Android debug APK built and installed on the connected phone.
- A 132-byte file was sent from the Linux NovaShare desktop app to the Android app. Both files had SHA-256 `2a0a5b7073a8f74d96a58ac1df46b7f06fe35dc5727821eae320f11da1a477ef`.
- A deliberate unreachable-address test showed a useful same-network/firewall message and did not create a destination file.
- Cancelling the Android save picker retained the verified download; reopening the picker saved the file without making a second request to the one-time invite.
- Direct Wi-Fi peer traffic between this Fedora host and phone did not connect, even with a temporary inbound port rule. The successful transfer used an ADB USB reverse tunnel; do not describe direct Wi-Fi as verified on this network. A router guest/client-isolation policy or host network restriction is still the likely cause.

## Next work

1. Run the Linux release build, install the refreshed app icon on Android, and inspect the platform icon result.
2. Commit and push version 0.1.1, push tag `v0.1.1`, and confirm all Linux, Windows, Android, and release GitHub Actions jobs finish successfully.
3. Test direct Android-to-Linux Wi-Fi sharing on a network that allows device-to-device traffic.
4. Configure and protect a persistent Android release keystore before shipping production APKs or Play Store bundles. Consider code signing for Windows.
5. Add an in-app updater only after choosing a stable Tauri updater signing key and documenting its lifecycle.
6. Review the LAN transfer protocol and permission model before claiming production security.
7. Continue the identity, pairing, server, and remote-access architecture work in the design documents.

## Resume

Read `README.md`, this file, and `NOVA_Architecture_Specification_v1.0.md`. The source conversation is the [NOVA Share ChatGPT project](https://chatgpt.com/g/g-p-6b2a38c9cf0881918ddf2c3999df17d5-nova-share/project).
