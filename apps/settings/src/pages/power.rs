//! Power: screen off, restart, power off (confirmed on the page).
use crate::{worker, Backend, SettingsWindow};
use slint::ComponentHandle;

pub fn connect(ui: &SettingsWindow) {
    ui.global::<Backend>().on_run_power(|what| {
        // /usr/local/bin/reboot and /usr/local/bin/poweroff ask taunix-hwd (only root may signal init)
        let cmd = if what == "reboot" { "reboot" } else { "poweroff" };
        worker::spawn(move || {
            let _ = std::process::Command::new(format!("/usr/local/bin/{cmd}")).status();
        });
    });
}
