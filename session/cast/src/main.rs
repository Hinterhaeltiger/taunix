//! taunix-castd: makes the device a speaker for phones (started by the session's autostart).
//!
//! Follows Settings > Casting (settings.json, each on unless switched off): the Bluetooth speaker (WirePlumber's
//! roles), AirPlay (shairport-sync) and, in debug builds, Spotify Connect (spotifyd).
mod airplay;
mod bluetooth;
mod speaker;
mod spotify;

use std::path::Path;
use std::time::Duration;
use taunix_core::settings::Settings;

fn installed(program: &str) -> bool {
    Path::new("/usr/bin").join(program).exists()
}

fn main() {
    let _lock = match taunix_core::paths::only_instance("taunix-castd") {
        Ok(Some(l)) => l,
        Ok(None) => {
            eprintln!("taunix-castd: already running");
            return;
        }
        Err(e) => {
            eprintln!("taunix-castd: lock: {e}");
            std::process::exit(1);
        }
    };
    let name = taunix_device::get().map(|p| p.name.clone()).unwrap_or_else(|_| "Taunix".into());
    // in memory: the sign-in a phone hands over is gone after a restart, or when this is switched off
    let cache = taunix_core::paths::runtime_dir().join("taunix-spotify");
    let config = taunix_core::paths::xdg_config();
    let mut air = speaker::Speaker::default();
    let mut spot = speaker::Speaker::default();
    loop {
        let s = Settings::load();

        match bluetooth::set(&config, s.cast_bluetooth()) {
            // the session starts it again
            Ok(true) => {
                if let Err(e) = std::process::Command::new("pkill").args(["-x", "wireplumber"]).status() {
                    eprintln!("taunix-castd: restart wireplumber: {e}");
                }
            }
            Ok(false) => {}
            Err(e) => eprintln!("taunix-castd: bluetooth: {e}"),
        }

        air.keep(s.airplay_speaker() && installed(airplay::PROGRAM), || airplay::command(&name));

        let wanted = taunix_core::DEBUG_BUILD && s.spotify_speaker() && installed(spotify::PROGRAM);
        if spot.keep(wanted, || spotify::command(&name, &cache)) || (!wanted && cache.exists()) {
            let _ = std::fs::remove_dir_all(&cache);
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}
