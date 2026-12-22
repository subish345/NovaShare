# Remote control

Remote control is a separate authorization domain from file sharing.

## Attended mode

- Show the incoming request on the host.
- Let the host approve selected capabilities.
- Keep an unmistakable active-session indicator visible.
- Provide immediate local disconnect and session locking.

## Unattended mode

- Disabled by default.
- Requires explicit local enrollment and strong device authentication.
- Uses a separate permission from file sharing.
- Supports allowlists, optional time windows, notifications, revocation, and emergency disable.
- Never provide stealth access or bypass OS permission dialogs.

## Capabilities

Potential modules include screen capture, video encoding, keyboard/mouse input, clipboard policy, multi-monitor discovery, file exchange, audit events, and explicitly authorized remote terminal access.

## Platform constraints

macOS requires user-granted screen-recording and accessibility permissions. Linux capture/input differs across X11, Wayland, and desktop environments. Windows needs a least-privilege service/session model. iOS is not a general-purpose remote desktop host; Android is not a remote-control host in the initial scope.
