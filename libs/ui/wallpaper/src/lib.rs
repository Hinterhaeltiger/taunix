//! Glass wallpapers, rendered on the device (replaces the host-side gen-wallpapers.py).
//!
//! A vivid colour field with soft colour blobs, and frosted wavy glass panes on top that refract,
//! tint and blur what is behind them (bright rims, sheen, soft shadow). Three colours per frame
//! that belong together, on a deep background in the main hue. Deterministic per seed.
//!
//! `ensure(seed, w, h)` renders once and caches `<seed>-<w>x<h>.png`, `...-blur.png` (half size)
//! and `...json` (palette) in ~/.cache/taunus/wallpaper.

mod par;
mod render;
pub use render::*;

#[cfg(feature = "device")]
mod cache;
#[cfg(feature = "device")]
pub use cache::*;
