# Port: Samsung Galaxy Tab S6 Lite (Wi-Fi, SM-P610, `gta4xlwifi`)

Branch `tabs6lite-port`. Status: groundwork only. Nothing is built, flashed or deployed for this device.

## What the device is (adb, stock Android 13, build P610XXS7FYD1)

| | |
|---|---|
| model / device | SM-P610 / gta4xlwifi |
| SoC | Exynos 9611 (`ro.board.platform=universal9611`) |
| bootloader | unlocked (`ro.boot.flash.locked=0`) |
| kernel | Samsung 4.14.113 (LineageOS tree: 4.14.356) |
| panel | 1200x2000, portrait, 60 Hz, density 240; panel driver `hx83102e` |
| touch | `sec_touchscreen` (Himax HX83102E), 1200x2000 |
| keys | `gpio_keys` (volume up/down, power), `Headset` (jack, volume keys), `sec_e-pen` (S Pen), sensors (ignore) |
| graphics | no DRM (`/dev/dri` missing). Framebuffer `/dev/graphics/fb0` (simple framebuffer, `CONFIG_FB_SIMPLE=y`). GPU `/dev/mali0`, Mali Bifrost r38p1 blob |
| Wi-Fi | Samsung SCSC `wlan0` (`scsc_wifibt`, `CONFIG_SCSC_WLAN`), firmware in `/vendor/etc/wifi` (proprietary) |
| audio | `CONFIG_SND_SOC_SAMSUNG_EXYNOS9610`, two cards in `/dev/snd` (`/sys/class/sound/card0`, `card1`), CS47L15/RT5665 codecs (variant to check) |
| storage | `sda` (eMMC), GPT names `boot`, `recovery`, `dtbo`, `vbmeta`, `userdata` (sda32), `super` (sda25, system and vendor inside) |
| access | `adb` as `shell` (uid 2000): no root, `/proc/bus/input`, `/sys/class/input/*/name`, `/proc/asound` denied |

## Sources

- LineageOS device tree, `lineage-23.2`: `android_device_samsung_gta4xlwifi` (BoardConfig: `TARGET_KERNEL_CONFIG := exynos9611-gta4xlwifi_defconfig`, shared `gta4xl-common`)
- LineageOS common tree: `android_device_samsung_gta4xl-common` (`BoardConfigCommon.mk`: `TARGET_KERNEL_SOURCE := kernel/samsung/gta4xl`, boot header v2, dynamic partitions, `configs/kernel/gta4xlwifi.cfg` for DTBO layout)
- LineageOS kernel: `android_kernel_samsung_gta4xl`, `lineage-23.2`, 4.14.356. defconfig `arch/arm64/configs/exynos9611-gta4xlwifi_defconfig`
  - Display: Samsung DPU framebuffer driver `drivers/video/fbdev/exynos/dpu20/` (decon/dsim, `cal_9610`), panel `hx83102e`. No DRM in the config (`CONFIG_DRM` unset), so `drivers/gpu/drm/exynos` is not used.
  - Wi-Fi: `drivers/net/wireless/scsc/`, Mali: `drivers/gpu/arm/bv_r38p1`
- Mainline (partial): [patch 3/3, Sept 2025](https://lists.infradead.org/pipermail/linux-arm-kernel/2025-September/1062489.html) adds only framebuffer, memory and buttons.

## What this means for Taunus

Taunus's UI is Slint on labwc (Wayland, DRM). This kernel has no DRM, so labwc cannot run. The working path is:

1. **Slint on the framebuffer, software renderer.** Slint 1.19 has a `linuxkms` (DRM) backend but no linuxfb backend. A small platform on `MinimalSoftwareWindow` (as in the headless UI tests) that writes to `/dev/graphics/fb0` is needed. Touch comes from evdev.
2. **No Wayland.** Shell, apps and tools use the layer-shell and control socket of `libs/platform/wl`. On this device that needs its own platform. The Show's shell can't be reused unchanged.
3. **GPU not used.** The Mali blob is Android-linked (bionic), so it won't run on musl. Software rendering is slower; check it on this CPU first (Exynos 9611: 4×A73 + 4×A53).
4. **Wi-Fi.** The SCSC driver is proprietary and needs `/vendor/etc/wifi` firmware. Test whether iwd works with it once booted.
5. **Boot.** Samsung boots an Android boot image (header v2, DTB in the image, separate DTBO) via Odin. The image needs our ramdisk (init). `super` holds system and vendor.

## Milestones

1. Kernel: build `exynos9611-gta4xlwifi_defconfig` from `android_kernel_samsung_gta4xl` with the taunus fragment (like athena's `kernel.fragment`), toolchain to be checked (LineageOS uses an Android clang). Not started.
2. Boot test: a boot image with our ramdisk, flashed with Odin. Keep a full stock firmware package for restore first. Not started.
3. First pixels: a fbdev Slint platform draws the gallery on `fb0`. Not started.
4. Touch and keys through evdev. Wi-Fi via iwd. Audio via the vendor ALSA cards.

## Open questions (run over adb, read-only)

    adb shell getevent -pl                        # done: names above
    adb shell 'ls -l /dev/graphics /dev/snd'      # sound nodes (permissions: check groups)
    adb shell 'ls /sys/class/net'                 # done: wlan0, p2p0, swlan0
    adb shell 'cat /sys/class/graphics/fb0/...'   # needs group graphics: not readable as shell
    adb shell 'ls -l /dev/block/by-name'          # done
    adb shell wm size                             # done: 1200x2000

Needs root or a userdebug build for `/sys` and `/proc` details. A stock build cannot give them.

## Not done or decided

- No device-specific code outside `devices/tabs6lite/`.
- `device.toml` is a draft with TBD entries. The profile format assumes a DRM connector (`display.output`), so it needs a framebuffer variant.
- Camera: not part of the port (privacy rules: never touch the camera without asking).
