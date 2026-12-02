# Taunus Linux

Alpine Linux (aarch64, musl) for touch devices. Everything on screen and every Taunus service is Rust.

| Directory | What |
|---|---|
| `apps/` | normal apps: [settings](apps/settings/README.md), [chat](apps/chat/README.md), [calendar](apps/calendar/README.md), [alarm](apps/alarm/README.md), [browser](apps/browser/README.md), [gallery](apps/gallery/README.md) |
| `session/` | run as the session user: [shell](session/shell/README.md), [clockd](session/clockd/README.md), [accounts](session/accounts/README.md), [voice](session/voice/README.md), [cast](session/cast/README.md) |
| `system/` | run as root: [keyd and authd](system/keyd/README.md), [system services](system/services/README.md), [splash](system/splash/README.md) |
| `libs/` | shared crates (below) |
| `tools/` | [tdt](tools/tdt/README.md) (debug tool), [xtask](tools/xtask/README.md) (build); each its own workspace |
| `image/` | the root filesystem: `packages.txt`, `rootfs/` (files), build scripts |
| `devices/<id>/` | one device: `device.toml`, `overlay/`, `kernel/` |
| `assets/` | files for the image that are no program or configuration: `ringtones/` |
| `docs/` | [design rules](docs/DESIGN.md), [open work](docs/TODO.md) |

## Shared crates (`libs/`)

| crate | what |
|---|---|
| `device` | the device profile (`/usr/share/taunus/device.toml`, from `devices/<id>/`): the only place programs learn about the hardware, including `form_factor = "tab" \| "tv"` |
| `nav` | navigation state machine |
| `focus` | keyboard and remote navigation for every Slint window: spatial focus moves, default focus, traps, Back, scrolling, when focus shows ([DESIGN.md §18](docs/DESIGN.md#18-form-factors-remote-and-keyboard)) |
| `core` | settings.json, text steps, passcode (same file format as ui.py), tdt keys, backlight, volume, apps (.desktop), control socket, springs/gestures |
| `kbd` | on-screen keyboard layers and key codes (us altgr-intl) |
| `privacy` | mic / camera / location in use (kernel state, GeoClue) |
| `camera` | the viewfinder for apps: raw sensor capture (V4L2, pipeline from the profile's `[camera.capture]`), software ISP (demosaic, white balance, auto exposure), frames for the theme's `CameraView`; example `camera-probe` (device) prints rates and statistics |
| `net` | Wi-Fi (iwd) and Bluetooth (BlueZ) over D-Bus, with agents, on a worker thread |
| `wallpaper` | on-device glass wallpaper renderer + palette/scheme; bin `taunus-wallpaper` |
| `devtools` | layout-bounds overlay and the socket `tdt layout` reads |
| `llm` | the on-device language model (`llama-server`) |
| `perf` | frame timing |
| `ringtones` | the device's ringtones (`res/ringtones/`): list with name and artist from the files' tags, looping player |
| `i18n` | translations: `lang/` files per program, `@tr` / `t!`, one language for the whole system |
| `wl` | Slint platform for layer-shell surfaces (shell, OSK) |
| `theme` | **global theming**: the design system (`theme/slint`: Theme, Icon, controls, lists, surfaces, keypad) imported as `@taunus/index.slint`, `Look` (colours + wallpaper + text size) and `apply!` for every app's `Theme` |

## Building

From the repository root, see [xtask](tools/xtask/README.md). Big outputs live behind the link `work`
(`ln -sfn DIR work`). The aarch64 build links against the Alpine sysroot from `image/build-sysroot.sh`.

    cargo xtask rootfs                                           # test, build, image
    cargo test --release --workspace
    cargo run --release -p taunus-gallery                        # PC window
    cargo run --release -p taunus-gallery -- --shot DIR          # PNG per page, no window
    cargo build --release --target aarch64-unknown-linux-musl -p taunus-gallery

GitHub builds every push and pull request (`.github/workflows/build.yml` → `tools/ci/check.sh`): both build types and
all tests in Alpine on arm64. A warning fails it. The compiler version is pinned in the script.

## Theming (every Slint app)

    # Cargo.toml                                    # build.rs
    [dependencies]    taunus-theme = { path = "../../libs/ui/theme" }        fn main() { taunus_theme::build::compile("ui/app.slint").unwrap(); }
    [build-dependencies] taunus-theme = { path = "../../libs/ui/theme", features = ["build"] }

In the `.slint` files: `import { Theme, Button, ListGroup, ... } from "@taunus/index.slint";` and `export { Theme }`
from the window file. In Rust, once per window (Slint globals live per window component):
`taunus_theme::apply!(ui.global::<Theme>(), &Look::current((1280, 800))?)` (render `Look` on a worker thread), and
`taunus_theme::attach!(ui)` once per window: form factor, the focus engine (keys and remote), the Back fallback and
the on-screen keyboard insets. Apps enable `taunus-theme/winit` so remote keys reach the engine.
Tokens live in `libs/ui/theme/slint/theme.slint`; how colours derive from the wallpaper lives in `taunus-wallpaper`.

## Form factors

`form_factor` in the device profile is `tab` (touch) or `tv` (remote, seen from afar). Settings › Developer › Form
factor overrides it on a device (after a restart); `TAUNUS_FORM_FACTOR=tv` does on the PC
(`TAUNUS_FORM_FACTOR=tv cargo run --release -p taunus-settings`). The gallery's toolbar switches it live. Rules:
[DESIGN.md §18](docs/DESIGN.md#18-form-factors-remote-and-keyboard). `tdt press up|down|left|right|ok|back|home|…`
sends a key like a remote does.

## Look

Colours come from the wallpaper: `taunus_wallpaper::scheme()` gives accent (≥ 4.5:1 on surfaces), tinted
surfaces and background; Rust sets them on the `Theme` global. Glass = blurred wallpaper at the element's
screen position + tint + light edge (`Glass`), `opaque: true` over apps. Inter (`libs/ui/theme/slint/fonts`, OFL),
Material Symbols Rounded (`libs/ui/theme/slint/icons`, Apache-2.0).

Icons: drop more SVGs from `@material-symbols/svg-400` (`rounded/<name>.svg`, version 0.48.3) into
`libs/ui/theme/slint/icons/` and regenerate `libs/ui/theme/slint/icons.slint`:

    cd libs/ui/theme/slint && { echo '// Generated from icons/*.svg (Material Symbols Rounded, weight 400, Apache-2.0: icons/LICENSE).'; \
      echo '// Regenerate: see README.md at the repository root. Use with Image { source: Icon.wifi; colorize: Theme.text; }'; echo 'export global Icon {'; \
      for f in icons/*.svg; do n=$(basename $f .svg); echo "    out property <image> ${n//_/-}: @image-url(\"$f\");"; done; echo '}'; } > icons.slint

## Developer tools (crate `devtools`)

Every app calls `taunus_devtools::register(name, &window)` per window and `taunus_devtools::serve(app)` once.
That gives it the layout bounds overlay (Settings > Developer > Show layout bounds: red elements, blue touch
areas, drawn with GL scissor clears after each frame) and a socket in `$XDG_RUNTIME_DIR/taunus-devtools/`
that `tdt layout [-a app] [file]` reads: the visible windows as Slint-like markup with the values on screen.
It walks Slint's item tree through `i-slint-core` (pinned to the workspace's Slint version) and needs debug
info in the generated code, which `taunus_theme::build::compile` turns on. A window has one rendering
notifier: use `taunus_devtools::on_render` (taunus-perf does) instead of `set_rendering_notifier`.

## License

Copyright (C) 2026 the Taunus authors.

Taunus is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License
as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.
It is distributed without any warranty; see [LICENSE](LICENSE). Third-party material: [THIRD-PARTY.md](docs/THIRD-PARTY.md).
