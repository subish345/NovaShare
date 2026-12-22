# NovaShare 0.1 local transfer

## Scope

The first executable milestone is a cross-platform file-sharing client for a pair of devices on one IPv4 network. The sender selects one regular file and runs a temporary listener. The recipient pastes a one-time invite and chooses a destination in the native save dialog. Android uses the Tauri filesystem bridge for user-selected content URIs.

This milestone does not implement NOVA accounts, device enrollment, mDNS, relay infrastructure, multi-file transfer, or remote control. Those parts of the broader architecture remain in the project documents and are not represented as finished features here.

## Invite and transfer flow

1. The sender binds a random TCP port on its local interfaces after the user chooses a file.
2. The app creates a temporary self-signed TLS certificate and a 256-bit random bearer token. It hashes the selected file with SHA-256.
3. The `NOVA1:` invite contains the IPv4 addresses, port, token, exact certificate DER, filename, expected size, and expected digest. The app shows the encoded invite for copying.
4. The recipient explicitly pastes the invite. The transfer client trusts only the certificate from that invite, sends the bearer token over TLS, and rejects redirects.
5. The receiver streams into a private temporary file and checks length and SHA-256 before opening the destination selected in the save dialog.
6. The sender token accepts one download attempt. The listener closes on stop, app exit, or after 15 minutes.

TLS and SHA-256 come from established libraries. This is a deliberately small application protocol, not a reviewed authentication or pairing protocol. Possession of an invite grants access to the chosen file once. The invite must therefore be shared only with the intended recipient using a channel the sender and recipient trust.

## Current limitations

- IPv4 only. The app does not discover peers; the invite carries addresses found on the sender.
- Both devices need NovaShare 0.1. There is no browser download page.
- A restrictive host firewall or guest Wi-Fi isolation can block a direct connection.
- A large file is hashed once before the invite appears and again by the receiver during transfer.
- Transfer progress, resumable downloads, folder transfer, and drag-and-drop are not included yet.
- The transport and invite format need independent security review before production use or integration with account/device authorization.

## Build

Use Node.js and the Tauri prerequisites for the target OS, then run `npm install` and `npm run tauri dev` in `apps/nova-desktop`. See the [README build and install instructions](../README.md#build-and-install-on-linux-windows-and-android) and [Fedora setup](./FEDORA_SETUP.md).
