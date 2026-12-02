---
sidebar_position: 3
title: Samsung Galaxy Tab S6 Lite
---

# Samsung Galaxy Tab S6 Lite

| | |
|---|---|
| Model | SM-P610 (Wi-Fi), codename `gta4xlwifi` |
| SoC | Samsung Exynos 9611 |
| Screen | 10.4 inch, 1200×2000, portrait, touch |
| Status | **port in progress: it cannot be installed yet** |

Nothing has been built or flashed for this tablet. Its kernel has no display driver (DRM) that Taunus's compositor
needs, so the port needs its own display path first. The state of the work and the plan are in the
[port notes](https://github.com/taunus-linux/taunix/blob/main/docs/ports/tabs6lite.md).

When it is ready, this page will describe the install through Odin and a custom boot image. Until then there is
nothing to install; do not flash experimental images to a tablet you cannot restore (keep the full stock firmware).

Want to help? See [Porting to a new device](../developer/system/porting).
