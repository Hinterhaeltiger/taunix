---
sidebar_position: 4
title: Raspberry Pi 4
---

# Raspberry Pi 4

| | |
|---|---|
| Model | Raspberry Pi 4 Model B (1 to 8 GB) |
| SoC | Broadcom BCM2711 (4× Cortex-A72) |
| Screen | an HDMI display (`rpi4`), or the official 7 inch DSI touch display (`rpi4-touch`) |
| Status | **experimental: the image is built, but it has not been started on a real Pi yet** |
| Form factor | `rpi4`: TV (remote or keyboard). `rpi4-touch`: tablet (touch) |

Two profiles exist: **`rpi4`** for an HDMI screen driven by a keyboard or a remote, and **`rpi4-touch`** for the
official touch display. They share everything else. The Pi boots from an **SD card**, so there is no recovery
environment and nothing is overwritten on the Pi itself: to go back, put your old SD card in.

## What you need

- A Raspberry Pi 4 and an SD card of at least 8 GB (every card is erased).
- A Linux computer with an SD card reader and the build tools ([building](../developer/getting-started/building)).
- A screen on the HDMI port (or the touch display), a USB keyboard, and for the debug build an Ethernet cable.

## Install

1. Build the image. In `build.conf` set `DEVICE=rpi4` (or `rpi4-touch`) and `BUILD_TYPE`:

   ```sh
   cargo xtask sdcard           # → out/sdcard-rpi4.img.gz
   ```

   There is no kernel to build: the kernel, the device trees and the Pi's GPU firmware come as Alpine packages
   (`linux-rpi`, `raspberrypi-bootloader`), listed in `devices/rpi4/packages.txt`.
2. Write it to the card. **Check the device name first** (`lsblk`): `dd` overwrites whatever you give it.

   ```sh
   gunzip -c out/sdcard-rpi4.img.gz | sudo dd of=/dev/sdX bs=4M conv=fsync status=progress
   ```

3. Put the card in the Pi and connect power. The first start takes a few minutes ("Setting up your device"), and the
   Pi restarts once more. Then Setup opens ([the first start](../user/basics/first-start)).

## Booting from USB

The same image boots from a USB stick or SSD: write it to the drive instead of the SD card (`of=/dev/sdX`), take the SD
card out and plug the drive into a blue USB 3 port. The system finds its partitions by label, wherever they are.

The Pi 4's boot firmware (the EEPROM) has supported USB boot since 2020. If the Pi shows a green or rainbow screen and
does nothing, update it once from Raspberry Pi OS (`sudo rpi-eeprom-update -a`) or with the Raspberry Pi Imager
(Other utility images → Bootloader → USB Boot), and check that USB is in the boot order. Some USB-to-SATA adapters do
not boot; try another one.

## Getting in

- **Debug builds** have SSH (key only, your `~/.ssh/id_ed25519.pub`) on the Ethernet port:
  `ssh root@rpi4.local`, or the address your router gave it.
- **Serial console:** 115200 baud on the GPIO header (pins 6, 8, 10: ground, TX, RX) shows the kernel and init
  messages. This is the way to find out why a Pi does not start.
- **`tdt`** reaches a device over a USB cable, and a Pi 4's USB-C port is power only. Release builds therefore cannot
  be reached with `tdt` yet.

## Known limits

- The user partition is 2 GiB. It does not grow to fill the card yet.
- Sound comes through HDMI only; the 3.5 mm jack and USB audio are not set up.
- HDMI-CEC (controlling the Pi with the TV's remote) is not set up. A USB or radio remote and a keyboard work as
  normal input devices.
- `cargo xtask deploy` (update over USB) does not work for the Pi: write a new card.
- The panel orientation and touch controller of `rpi4-touch` are guesses to be measured on the device
  (`devices/rpi4-touch/`).

Details and open questions are in the [port notes](https://github.com/taunus-linux/taunix/blob/main/docs/ports/rpi4.md).
