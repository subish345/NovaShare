# File transfer

## User-visible behavior

Support files, folders, text, links, images, and clipboard payloads. Show destination, file metadata, progress, completion, cancellation, and local transfer history. Large files should stream and resume safely after interruption.

## Security requirements

- Create fresh per-transfer content keys and encrypt before data leaves the sender.
- Authenticate the recipient and manifest.
- Authenticate chunks and bind them to transfer ID, file ID, chunk index, and protocol version.
- Guarantee nonce uniqueness for each key.
- Verify final byte count and content hash before reporting success.
- Reject expired/replayed sessions and support safe cancellation and resume.
- Never blindly overwrite files, follow attacker-controlled paths, or trust discovery metadata.
- Keep plaintext and keys out of logs and crash reports where practical.
- Relay only ciphertext; the recipient performs decryption locally.

## Protocol status

These are requirements, not a finalized format or cryptographic protocol. Choose a reviewed construction and maintained libraries before implementation. Document chunk sizing, manifest encoding, resume tokens, collision handling, integrity failures, and cleanup behavior in a versioned protocol decision.
