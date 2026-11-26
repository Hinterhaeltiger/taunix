# taunix-gallery

Every widget and text style of the design system, arranged like the real screens, in the colours of a freshly
rendered wallpaper. Pages: Home, Settings, Lock, Controls, Overlays, Camera. The camera runs only while its page is
open. Does not change settings.

On the device it is installed in **debug builds only**.

    cargo run --release -p taunix-gallery                      # window on the PC
    cargo run --release -p taunix-gallery -- --shot DIR        # one PNG per page, no window
    cargo run --release -p taunix-gallery -- --seed N --text-step 0-4

Add new widgets here. `data/` holds its `.desktop` file and icon. Design rules: `../../docs/DESIGN.md`.
