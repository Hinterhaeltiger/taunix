---
sidebar_position: 1
sidebar_label: Overview
title: Devices
---

# Devices

Taunus Linux is installed on a device's own storage, replacing what runs there. These devices are supported:

| Device | Status | Install guide |
|---|---|---|
| Amazon Echo Show 8 (2nd gen, codename `athena`) | works | [Echo Show 8](athena) |
| Samsung Galaxy Tab S6 Lite (Wi-Fi, `tabs6lite`) | port in progress | [Galaxy Tab S6 Lite](tabs6lite) |
| Raspberry Pi 4 (`rpi4`, `rpi4-touch`) | experimental, untested on hardware | [Raspberry Pi 4](rpi4) |

A new device is added with a *device profile*, so the system and its apps stay the same across devices; see
[Porting to a new device](../developer/system/porting).

## Before you install

- **Installing replaces the original system.** Keep a backup of the original partitions (each guide says how) if you
  ever want to go back.
- Installing needs a **computer** with a USB cable. All steps are done from the computer; there is no installer on the
  device.
- Build the image yourself from the source ([building](../developer/getting-started/building)) or take a release
  image from the project's [Releases](https://github.com/taunus-linux/taunix/releases) page, which has one root
  filesystem image per device, each with a checksum. Check it with `sha256sum -c`.

:::note //2bi
The Releases page has the root filesystem image only. The kernel image is not published (on the Echo Show it is built
with a tuning table from your own device), so today the install guides start from a source build. A flashing tool that takes a downloaded image is planned.
:::

## Two kinds of install

| | When | Tool |
|---|---|---|
| **First install** | the device runs its original system, or nothing | a recovery environment (TWRP) and `cargo xtask flash`; a Raspberry Pi: write an SD card |
| **Update** | the device already runs Taunus | `cargo xtask deploy` over USB; user data stays |

After either, the device restarts twice: the second start runs the package scripts with a progress bar
("Setting up your device"). Don't unplug it. Then [the first start](../user/basics/first-start) walks you through
Wi-Fi, display and passcode.
