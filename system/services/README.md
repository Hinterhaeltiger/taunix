# System services (root)

Small root programs, one binary each in `src/bin/`; testable logic in `src/`. Hardware facts come from the device
profile (`../../libs/device`).

| Program | Job | Run by |
|---|---|---|
| `taunix-usb` | USB gadget: serial console and network (172.16.42.1, DHCP for the PC) | `/init` |
| `taunix-datamount` | mounts the user partition at `/data`; `/home`, `/root`, `/var/lib/iwd`, `/var/lib/bluetooth`, `/var/log` come from it | `/init` |
| `taunix-firstboot` | one-time setup that package scripts could not do while building the image | `/init` |
| `taunix-hwd` | buttons and switches on `/run/taunix-hwd.sock`; power off / reboot and the experimental display refresh rate for the session | OpenRC |
| `taunix-flash` | installs a new system image from the running system (static binary, finishes from RAM) | `cargo xtask deploy` |
| `resolvconf` | DNS settings for iwd | iwd |
| `poweroff`, `reboot` | root runs the real command, the session user asks `taunix-hwd` | anyone |

`taunix-datamount` formats `/data` only on a new image without a filesystem there, after a factory reset, or after
`cargo xtask deploy --wipe-data`.

`taunix-flash` writes nothing to the system partition unless everything verified first. Log:
`/var/log/taunix-flash.log`. Details at the top of `src/bin/taunix-flash.rs`.
