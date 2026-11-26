//! About: device facts; five taps on the name offer developer mode; "Set up again".
use super::sysinfo;
use crate::{worker, Backend, InfoRow, SettingsWindow};
use slint::{ComponentHandle, ModelRc, VecModel};
use std::cell::Cell;
use std::time::{Duration, Instant};
use taunix_core::{control::send, settings::Settings};

const TAPS: u32 = 5;
/// Taps further apart than this start counting again.
const WINDOW: Duration = Duration::from_secs(2);

pub fn row(label: &str, value: &str) -> InfoRow {
    InfoRow { label: label.into(), value: value.into() }
}

fn rows(i: &sysinfo::Info) -> Vec<InfoRow> {
    // BUILD_TYPE of cargo xtask, compiled in
    let build = if taunix_core::DEBUG_BUILD { "Debug build" } else { "Release build" };
    vec![row("Device", &i.device), row("Name", &i.name), row("Storage", &i.storage), row("IP address", &i.ip), row("Build", build)]
}

/// Refreshed whenever the page is opened (storage and IP change).
pub fn refresh(ui: &SettingsWindow) {
    ui.global::<Backend>().set_about(ModelRc::new(VecModel::from(rows(&sysinfo::gather()))));
}

pub fn connect(ui: &SettingsWindow) {
    refresh(ui);
    let b = ui.global::<Backend>();
    let taps = Cell::new((0u32, Instant::now() - WINDOW));
    let weak = ui.as_weak();
    b.on_about_name_tap(move || {
        let Some(ui) = weak.upgrade() else { return };
        let (n, last) = taps.get();
        let n = if last.elapsed() < WINDOW { n + 1 } else { 1 };
        taps.set((n, Instant::now()));
        let hint = if Settings::load().developer() {
            "Developer mode is on (Settings > Developer).".to_string()
        } else if n >= TAPS {
            taps.set((0, Instant::now()));
            worker::spawn(|| {
                send("developer ask"); // the shell asks for confirmation on the device and starts tdtd
            });
            String::new()
        } else if n >= 2 {
            format!("{} more tap{} to turn on developer mode", TAPS - n, if TAPS - n > 1 { "s" } else { "" })
        } else {
            String::new()
        };
        ui.global::<Backend>().set_dev_hint(hint.into());
        let weak = ui.as_weak();
        slint::Timer::single_shot(Duration::from_secs(3), move || {
            if let Some(ui) = weak.upgrade() {
                ui.global::<Backend>().set_dev_hint("".into());
            }
        });
    });
    b.on_factory_reset(|| {
        worker::spawn(|| {
            send("factory-reset"); // the shell asks for the passcode and confirmation on the device
        });
    });
    b.on_setup_again(|| {
        worker::spawn(|| {
            let _ = std::process::Command::new("/usr/local/bin/taunix-setup").arg("--all").spawn();
        });
    });
}
