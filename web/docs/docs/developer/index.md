---
sidebar_position: 1
sidebar_label: Overview
title: Developer documentation
---

# Developer documentation

Taunus Linux is Alpine Linux (aarch64, musl) plus a set of Rust programs: a shell (home screen, recents, lock
screen, on-screen keyboard), apps, user daemons and root services. Every screen is drawn with
[Slint](https://slint.dev) and the Taunus design system.

- **[Getting started](getting-started/building)**: build the system, find your way in the source tree, reach a
  device with `tdt`, run the tests.
- **[Writing apps](apps/first-app)**: the app interface: a Slint window with the Taunus theme, translations, the
  lifecycle, keys and the remote, embedding web pages, developer tools.
- **[UI components](components/overview)**: reference of the design system: tokens and every widget.
- **[Platform APIs](apis/overview)**: the Rust libraries and the sockets of the system's services (clock, accounts,
  voice, shell, …).
- **[System](system/architecture)**: architecture, security model, images and updates, porting to a new device.
- **[Design guidelines](design/guidelines)**: the rules every screen follows.

## How the pieces fit

```text
labwc (Wayland compositor)
├── taunus-shell        one process, many layer-shell surfaces: home, recents, lock, keyboard, dialogs
├── apps                normal windows (Settings, Clock, Calendar, Chat, Browser) through a sandbox socket
└── user daemons        taunus-clockd · taunus-accountsd · taunus-voice · taunus-castd   (JSON over Unix sockets)
root services           taunus-keyd · taunus-authd · taunus-hwd · taunus-datamount · taunus-flash · …
```

The directory says the privilege: `apps/` (normal apps), `session/` (shell and user daemons), `system/` (root
services), `libs/` (shared crates), `tools/` (`tdt`, `xtask`), `image/`, `devices/`.
