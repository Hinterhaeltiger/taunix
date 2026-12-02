//! Sound: master volume.
use crate::{worker, Backend, SettingsWindow};
use slint::ComponentHandle;
use taunus_core::hw;

pub fn refresh(ui: &SettingsWindow) {
    ui.global::<Backend>().set_volume(hw::volume_get());
}

pub fn connect(ui: &SettingsWindow) {
    let b = ui.global::<Backend>();
    refresh(ui);
    b.on_set_volume(|v| worker::spawn(move || hw::volume_set(v)));
}
