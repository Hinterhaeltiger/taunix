//! Developer: tdt switches, system information, allowed computers. Also decides whether the
//! sidebar shows the Developer entry (polled: the shell turns developer mode on after its popup).
use super::{about::row, refresh as rate, sysinfo};
use crate::{worker, Backend, KeyRow, LauncherApp, SettingsWindow};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::time::Duration;
use taunix_core::rootdebug::{self, fingerprint};
use taunix_core::{control::send, settings::Settings, tdt};

/// What rooted debugging needs in this build (decided when it was built: BUILD_TYPE).
fn root_footer() -> String {
    if taunix_core::DEBUG_BUILD {
        "Debug build: rooted debugging lets every allowed computer run commands as root (tdt --root), over USB and \
         Wi-Fi. After a restart you are asked again whether to keep it on."
            .into()
    } else {
        format!(
            "Rooted debugging lets one allowed computer run commands as root (tdt --root), over the USB cable only. It \
             needs your passcode, at least {} digits (Settings › Security), and ends after a restart or after {} hours.",
            rootdebug::MIN_PASSCODE,
            rootdebug::LIFETIME / 3600
        )
    }
}

/// For which computer(s), until when.
fn root_info(keys: &[(String, String)]) -> String {
    let Some(a) = rootdebug::state() else { return String::new() };
    let who = match &a.keys[..] {
        [k] => keys.iter().find(|(x, _)| x == k).map(|(_, n)| n.clone()).filter(|n| !n.is_empty()).map(|n| format!("{n} · {}", fingerprint(k))).unwrap_or_else(|| fingerprint(k)),
        ks => format!("{} computers", ks.len()),
    };
    if a.expires == 0 {
        who
    } else {
        format!("{who} · until {}", taunix_core::time::strftime_at("%H:%M", rootdebug::expiry_wall(a.expires)))
    }
}

pub fn refresh(ui: &SettingsWindow) {
    let b = ui.global::<Backend>();
    let s = Settings::load();
    let keys = tdt::keys();
    b.set_developer(s.developer());
    b.set_dev_on(s.developer());
    b.set_dev_root(s.developer() && rootdebug::state().is_some());
    b.set_dev_root_info(root_info(&keys).into());
    b.set_dev_root_footer(root_footer().into());
    b.set_dev_bounds(s.layout_bounds());
    let i = sysinfo::gather();
    b.set_dev_info(ModelRc::new(VecModel::from(vec![row("System", &i.system), row("Kernel", &i.kernel), row("Memory", &i.memory), row("Uptime", &i.uptime)])));
    let keys: Vec<KeyRow> = keys
        .into_iter()
        .map(|(key, name)| KeyRow { name: if name.is_empty() { "Computer".into() } else { name.into() }, fingerprint: fingerprint(&key).into(), id: key.into() })
        .collect();
    b.set_dev_keys(ModelRc::new(VecModel::from(keys)));
    rate::show(ui);
}

/// Apps that are not Taunix's, with whether they are on the launcher. Only touches the model when it changed.
fn refresh_launcher(ui: &SettingsWindow) {
    let on = Settings::load().launcher_apps();
    let rows: Vec<LauncherApp> = taunix_core::apps::all()
        .into_iter()
        .filter(|a| a.should_show() && !a.is_taunix())
        .map(|a| LauncherApp { on: on.contains(&a.id), id: a.id.into(), name: a.name.into() })
        .collect();
    let b = ui.global::<Backend>();
    let model = b.get_launcher_apps();
    let same = model.row_count() == rows.len() && rows.iter().enumerate().all(|(i, r)| model.row_data(i).is_some_and(|m| m.id == r.id && m.on == r.on));
    if !same {
        b.set_launcher_apps(ModelRc::new(VecModel::from(rows)));
    }
}

pub fn connect(ui: &SettingsWindow) {
    rate::connect(ui);
    refresh(ui);
    refresh_launcher(ui);
    let weak = ui.as_weak();
    ui.global::<Backend>().on_set_launcher_app(move |id, on| {
        let mut list = Settings::load().launcher_apps();
        list.retain(|a| a.as_str() != id.as_str());
        if on {
            list.push(id.to_string());
        }
        let _ = Settings::save([("launcher_apps".to_string(), serde_json::json!(list))]);
        if let Some(ui) = weak.upgrade() {
            refresh_launcher(&ui);
        }
    });
    let b = ui.global::<Backend>();
    let weak = ui.as_weak();
    b.on_set_developer_off(move || {
        worker::spawn(|| {
            send("developer off");
        });
        if let Some(ui) = weak.upgrade() {
            let b = ui.global::<Backend>();
            b.set_developer(false);
            b.set_page(7); // About
        }
    });
    let weak = ui.as_weak();
    b.on_set_dev_root(move |on| {
        worker::spawn(move || {
            send(if on { "developer root ask" } else { "developer root off" });
        });
        // the switch follows the real state: the shell asks on the device first, taunix-authd decides
        if let Some(ui) = weak.upgrade() {
            ui.global::<Backend>().set_dev_root(rootdebug::state().is_some());
        }
    });
    // every app watches settings.json and switches its overlay by itself
    b.on_set_dev_bounds(|on| {
        let _ = Settings::save([("layout_bounds".to_string(), on.into())]);
    });
    let weak = ui.as_weak();
    b.on_remove_key(move |id| {
        let keys: Vec<_> = tdt::keys().into_iter().filter(|(k, _)| k.as_str() != id.as_str()).collect();
        let _ = tdt::save_keys(&keys);
        // rooted debugging follows the allowed computers
        worker::spawn(|| {
            send("developer root refresh");
        });
        if let Some(ui) = weak.upgrade() {
            refresh(&ui);
        }
    });

    // keep the entry, the switches and the key list in step with what the shell changes
    let weak = ui.as_weak();
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, Duration::from_secs(1), move || {
        if let Some(ui) = weak.upgrade() {
            refresh(&ui);
        }
    });
    std::mem::forget(timer); // lives as long as the program
}
