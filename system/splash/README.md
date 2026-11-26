# taunix-splash

The boot screen: wordmark and loading bar, drawn directly to `/dev/fb0` (as root) until the shell is up. `/init`
starts it first; the OpenRC service only makes sure one is running.

| Input | Effect |
|---|---|
| OpenRC services started | fill the first 80 % of the bar |
| `/run/taunix-progress` | shows this percentage instead (first-boot setup) |
| `--update BYTES` | follows a system image being written (used by `taunix-flash`) |
| `/tmp/taunix-ready` | written by the shell: the boot screen ends |

It leaves the bar's fill in `/run/taunix-splash.fill`, where the shell's copy of the screen continues from.

    taunix-splash --shot FILE.ppm [PERCENT]      one frame to a file, for a preview on the PC

`assets/gen_labels.py` regenerates the text bitmaps and the shell's wordmark image.
