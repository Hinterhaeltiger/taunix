//! Keyboard: show/hide the on-screen keyboard (the try-it field is a plain text field).
use crate::{worker, Backend, SettingsWindow};
use slint::ComponentHandle;
use taunus_core::control::send;

pub fn connect(ui: &SettingsWindow) {
    ui.global::<Backend>().on_toggle_keyboard(|| {
        worker::spawn(|| {
            send("keyboard toggle");
        })
    });
}
