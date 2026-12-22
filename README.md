# NOVA / NovaShare

NOVA is a cross-platform private device ecosystem for secure sharing and authorized remote access. This repository now includes **NovaShare 0.1.1**, a working MVP for sending one file directly to another NovaShare device on the same IPv4 network.

Downloads are available for Linux, Windows, and Android.

The supplied NovaShare mark is used for the desktop and Android app icons. The Android launcher icon uses a white adaptive background to match the asset sheet.

## Download a published build

Open the [NovaShare releases page](https://github.com/subish345/NovaShare/releases/latest) and download the file for your operating system. Each published release contains Linux packages, Windows installers, and an Android ARM64 APK.

The GitHub Actions workflow builds on pushes to `main`, pull requests, and manual runs. To publish public downloads, update the version in the root `Cargo.toml`, `apps/nova-desktop/package.json` and lockfile, and `apps/nova-desktop/src-tauri/tauri.conf.json`. Commit and push those changes, then create and push a matching version tag. For example:

```bash
git tag v0.1.1
git push origin v0.1.1
```

The tag must match the app version. Actions builds all three platforms and attaches their files to a GitHub Release. Push a new version tag the same way for each update. Existing installations do not update themselves yet; they can download and install the new release manually.

The Android download is a debug-signed ARM64 APK for sideloading. It is not a Play Store build, and a production Android signing key has not been configured. Windows installers are also not code-signed, so Windows may show a publisher warning.

## Build and install from source

These commands build installable files from this source folder. Linux artifacts can be built on Fedora. Windows packages must be built on Windows, and Android packages must be built with the Android SDK/NDK installed.

### Linux (Fedora)

From the app directory:

```bash
cd apps/nova-desktop
npm ci
npm run tauri build
```

The installers are written under `target/release/bundle/`:

- RPM: `target/release/bundle/rpm/`
- Debian package: `target/release/bundle/deb/`
- AppImage: `target/release/bundle/appimage/`

Install the RPM on Fedora with `sudo dnf install ./target/release/bundle/rpm/NovaShare-*.rpm`. Tauri uses Rust, GTK 3, and WebKitGTK; see [Fedora setup](./docs/FEDORA_SETUP.md).

### Windows 10 or later

Copy or clone this project onto a Windows computer. Install Node.js, Rust, and the [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/#windows), then run in PowerShell:

```powershell
cd apps/nova-desktop
npm ci
npm run tauri build
```

Tauri emits MSI and NSIS installers under `target\release\bundle\msi\` and `target\release\bundle\nsis\`. Open either installer on the Windows computer to install NovaShare.

### Android

Install Android Studio or the Android command-line tools, an Android SDK platform, platform-tools, and a side-by-side NDK. Set `ANDROID_HOME` and `NDK_HOME` as described in the [Tauri Android prerequisites](https://v2.tauri.app/start/prerequisites/#android). Then run:

```bash
cd apps/nova-desktop
npm ci
npm run tauri android init
npm run tauri android build -- --debug --apk --target aarch64
```

The ARM64 APK is generated in the Android Gradle output under `apps/nova-desktop/src-tauri/gen/android/app/build/outputs/apk/`. Install it on a connected USB-debugging device with `adb install -r <path-to-apk>`, or copy the APK to the phone and open it there. Android may ask you to allow installation from that file manager. The workflow publishes a debug-signed sideload APK; a production Play Store signing key has not been configured.

### Development preview

For a live desktop preview, run `npm run tauri dev` from `apps/nova-desktop`. For a connected Android device, run `npm run tauri android dev` from that same directory.

## Use NovaShare

1. Run NovaShare on both devices and connect them to the same network.
2. On the sending device, choose one file and copy the generated invite.
3. Send the invite to the intended recipient over a channel you trust.
4. On the receiving device, paste the invite, choose a save folder, and receive the file.

An invite expires after 15 minutes and allows one download attempt. The receiver uses the exact TLS certificate carried in the invite and checks the received size and SHA-256 digest before opening the destination selected in the native save dialog.

### Connection troubleshooting

Both devices need a local network that allows device-to-device traffic. Guest Wi-Fi and client-isolation settings can block transfers even when both devices show the same network name. A firewall on the sending device can also block NovaShare's temporary inbound TCP connection. Allow NovaShare on a trusted private network and check the receiver's connection message if a transfer times out.

This early release does not include cloud accounts, device pairing, automatic peer discovery, relay support, multi-file transfers, or remote control. It binds a temporary listener to the sender's network interfaces when a share starts, so use a trusted network and only pass an invite to its intended recipient. The local transfer protocol has not had a security review and is not a production-security claim.

## Architecture

The frozen decisions and detailed requirements are in [NOVA_Architecture_Specification_v1.0.md](./NOVA_Architecture_Specification_v1.0.md) and [docs/](./docs/).

## Fedora setup

See [docs/FEDORA_SETUP.md](./docs/FEDORA_SETUP.md) for the local environment status and setup commands. Do not initialize a database or expose server ports before local service configuration is designed.

## Project state and handoff

See [ANTIGRAVITY_HANDOFF.md](./ANTIGRAVITY_HANDOFF.md) for the current state and the next project steps. The app implementation and protocol notes are under [apps/nova-desktop](./apps/nova-desktop) and [docs/LOCAL_TRANSFER_MVP.md](./docs/LOCAL_TRANSFER_MVP.md).

## Resume in Antigravity

Read [ANTIGRAVITY_HANDOFF.md](./ANTIGRAVITY_HANDOFF.md) for current status and next steps. The source conversation is the [NOVA Share ChatGPT project](https://chatgpt.com/g/g-p-6b2a38c9cf0881918ddf2c3999df17d5-nova-share/project).
