//! taunus-castd: makes the device a speaker for phones (started by the session's autostart).
//!
//! Follows Settings > Casting (settings.json, each on unless switched off): the Bluetooth speaker (WirePlumber's
//! roles), AirPlay (shairport-sync) and, in debug builds, Spotify Connect (spotifyd).
mod airplay;
mod bluetooth;
mod speaker;
mod spotify;

use std::path::Path;
use std::time::Duration;
use taunus_core::settings::Settings;

fn installed(program: &str) -> bool {
    Path::new("/usr/bin").join(program).exists()
}

fn main() {
    let _lock = match taunus_core::paths::only_instance("taunus-castd") {
        Ok(Some(l)) => l,
        Ok(None) => {
            eprintln!("taunus-castd: already running");
            return;
        }
        Err(e) => {
            eprintln!("taunus-castd: lock: {e}");
            std::process::exit(1);
        }
    };
    let name = taunus_device::get().map(|p| p.name.clone()).unwrap_or_else(|_| "Taunus".into());
    // in memory: the sign-in a phone hands over is gone after a restart, or when this is switched off
    let cache = taunus_core::paths::runtime_dir().join("taunus-spotify");
    let config = taunus_core::paths::xdg_config();
    let mut air = speaker::Speaker::default();
    let mut spot = speaker::Speaker::default();
    loop {
        let s = Settings::load();

        match bluetooth::set(&config, s.cast_bluetooth()) {
            // the session starts it again
            Ok(true) => {
                if let Err(e) = std::process::Command::new("pkill").args(["-x", "wireplumber"]).status() {
                    eprintln!("taunus-castd: restart wireplumber: {e}");
                }
            }
            Ok(false) => {}
            Err(e) => eprintln!("taunus-castd: bluetooth: {e}"),
        }

        air.keep(s.airplay_speaker() && installed(airplay::PROGRAM), || airplay::command(&name));

        let wanted = taunus_core::DEBUG_BUILD && s.spotify_speaker() && installed(spotify::PROGRAM);
        if spot.keep(wanted, || spotify::command(&name, &cache)) || (!wanted && cache.exists()) {
            let _ = std::fs::remove_dir_all(&cache);
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}
