---
sidebar_position: 2
title: Amazon Echo Show 8 (2nd gen)
---

# Amazon Echo Show 8 (2nd gen)

| | |
|---|---|
| Codename | `athena` |
| SoC | MediaTek MT8183, 2 GB RAM |
| Screen | 8 inch, 1280×800, landscape, touch |
| Status | supported; this is the project's reference device |
| Form factor | tablet (touch); a remote or keyboard works too ([TV and remote](../user/tv/remote)) |

## What you need

- The device, with its **bootloader unlocked and TWRP installed** as recovery. The install starts from TWRP and
  never touches the bootloader, so TWRP stays and the device can always be restored. How to unlock and install TWRP
  is not covered here yet.
- A Linux computer with a USB cable, `adb` and the build tools ([building](../developer/getting-started/building)).
- A **backup of the original system**, made once from TWRP (Backup → boot, system, vendor). It lets you go back.

## First install

1. Build everything for this device. In `build.conf` set `DEVICE=athena` and `BUILD_TYPE=release` (a *debug* build
   adds SSH and a serial console and is meant for development).

   ```sh
   cargo xtask all          # kernel + boot image + root filesystem image
   ```

   The kernel is the mainline port for this device by the TECHO5 project. The speaker amplifier needs Amazon's tuning
   table, which may not be redistributed, so the build reads it from **your own device's original boot image** (the
   `boot` image in your backup). That is also why the project publishes no ready-made kernel image. The kernel step
   is described in `devices/athena/kernel/build-kernel.sh`.
2. Boot the device into **TWRP** and connect it by USB. `adb get-state` must print `recovery`.
3. Write the images:

   ```sh
   cargo xtask flash
   adb reboot
   ```

   This writes only the `boot` and `system` partitions, in pieces, and checks each by a hash read back from the
   device. Your user partition is not touched.
4. The first start takes a few minutes ("Setting up your device"). Don't unplug the device. It restarts once more,
   then Setup opens.

## Updating

When Taunus already runs, no recovery is needed:

```sh
cargo xtask deploy            # a new root filesystem image over USB; user data stays
cargo xtask deploy --boot     # also a new kernel image
cargo xtask sync              # only programs and files, no restart of the device
```

`deploy` and `sync` need *Rooted debugging* in Settings › Developer on the device
([device access](../developer/getting-started/device-access)). `--wipe-data` additionally erases all user data.

## Going back to the original system

From TWRP, with the backup folder you made:

```sh
cargo xtask flash --restore /path/to/backup
```

## If it does not start

- The screen shows "no /sbin/init" or the device stays dark: boot into TWRP (the button combination of your unit)
  and run `cargo xtask flash` again.
- `tdt devices` lists the device over USB once the system is up; `tdt shell` opens a shell on it.
