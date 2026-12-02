#!/bin/sh
# Builds the wallpaper renderer as WebAssembly into web/www/wallpaper.wasm (committed: Pages has no Rust build).
set -e
cd "$(dirname "$0")"
cargo build --release -j"$(nproc)" --target wasm32-unknown-unknown --target-dir ../../work/cargo-target/wallpaper-web
cp ../../work/cargo-target/wallpaper-web/wasm32-unknown-unknown/release/taunus_wallpaper_web.wasm ../../web/www/wallpaper.wasm
ls -l ../../web/www/wallpaper.wasm
