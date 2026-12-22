# Platform support

| Platform | Sharing | Remote control | Native integration direction |
| --- | --- | --- | --- |
| Fedora / Linux | Yes | Yes, within compositor/session limits | KDE Dolphin action; GNOME Nautilus extension or desktop action |
| Windows | Yes | Yes, with least-privilege host model | Explorer context menu and supported Share integration |
| macOS | Yes | Yes, after user permissions | Finder Quick Action and Share extension |
| iOS | Yes | Limited by OS policy; not a general-purpose host | Share Extension |
| Android | Yes | Not a general-purpose remote-control host in initial scope | Android Sharesheet |

Provide in-app sharing, drag-and-drop, CLI, and a local authenticated API as fallbacks. Do not promise an integration in every app's share menu. Show a capability matrix and explain required OS permissions before a feature is enabled.
