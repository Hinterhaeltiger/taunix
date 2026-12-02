# Port: Raspberry Pi 4 Model B (`rpi4`, `rpi4-touch`)

Status: the SD card image builds (`cargo xtask sdcard`); **it has not been started on a Pi yet**. Everything below is
written from the kernel's, firmware's and Alpine's documentation and the contents of their packages.

## Decisions

| | |
|---|---|
| Kernel | Alpine's `linux-rpi` (6.18, aarch64): ext4, SD (bcm2835/sdhci-iproc), GPT and initrd support are built in; `vc4` (display), `v3d` (GPU) and `brcmfmac` are modules, loaded by udev. No kernel build, no initramfs: `root=PARTUUID=…` on the command line. |
| Boot | the Pi's own firmware (`raspberrypi-bootloader`: `start4.elf`, `fixup4.dat`) reads a FAT32 partition: `vmlinuz-rpi`, `bcm2711-rpi-4-b.dtb`, `overlays/`, `config.txt`, `cmdline.txt` (`devices/<id>/boot/`). |
| Disk | DOS partition table (the firmware's own format), 1 FAT32 `TAUNUS`, 2 ext4 `rpi4-root`, 3 ext4 `rpi4-data`. No GPT names: `taunus-system` finds the system and user partitions by the ext4 labels in the profile when the disk has no names. |
| Image | `cargo xtask sdcard` builds the root filesystem as for any device, then writes the boot volume (library `fatfs`, no root, no mtools), the table and the partitions into one file. |
| Profiles | `rpi4` (HDMI, `form_factor = "tv"`) and `rpi4-touch` (DSI 7 inch, `tab`) which `extends` it: its overlay, packages and boot files apply on top of the parent's. |
| Network | Ethernet (`ifupdown-ng`, DHCP on `eth0`), Wi-Fi through iwd (`brcmfmac`, firmware packages in `packages.txt`). |
| Access | a Pi 4 has no USB device port (USB-C is power only), so there is no USB gadget and no `tdt` link. Debug builds: SSH over Ethernet and the GPIO serial console. |

USB boot: the firmware loads the same files from a USB drive (EEPROM since 2020, `BOOT_ORDER` with USB), the kernel finds
the root by `PARTUUID` on any disk, and `taunus-system` finds the other partitions by label on any disk when they are not
on the profile's `disk`.

## Open questions (to check on a Pi)

- Does the firmware start `vmlinuz-rpi` (a compressed arm64 image) with `kernel=` in `config.txt`, as Alpine's own Pi
  images do? Does `taunus-init` get to `/init` with `init=/init` and no initramfs?
- Does `vc4` load early enough for `taunus-splash` and labwc (it is a module; the firmware framebuffer shows until then)?
- Does mesa's `v3d` driver run labwc and Slint's GL renderer well on a Pi 4? (Fallback: software rendering.)
- Sound: card id `vc4hdmi0` and its UCM profile (`alsa-ucm-conf`); PipeWire's default sink.
- `rpi4-touch`: the panel's orientation (rotation 0 or 180), the touch controller's input name (`generic ft5x06 (79)` is a
  guess), the touch matrix.
- Wi-Fi regulatory domain, Bluetooth firmware (`BCM4345C0.hcd` from `bluez-firmware`), `hciattach` at boot.

## Not done

- The user partition (`/data`) does not grow to the card.
- HDMI-CEC remote input (`cec-gpio`, `ir-keytable`), analog audio, USB audio, the camera connector.
- Updates: `deploy` and `taunus-flash` write GPT partitions of a flash device; for the Pi a new card is written.
- An A/B or recovery scheme: none, the card is the recovery.
- `tdt` over the network (release builds).
