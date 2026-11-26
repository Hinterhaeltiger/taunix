//! Wi-Fi and Bluetooth, over the `taunix-net` worker (iwd / BlueZ on D-Bus). The worker thread reports
//! with events; they are turned into list rows on the UI thread.
use crate::{Backend, NetRow, SettingsWindow};
use slint::{ComponentHandle, ModelRc, VecModel};
use taunix_net::{self as net, Event, Status};

/// 0..3 bars from dBm (the same thresholds the Python Settings used).
pub fn signal_level(dbm: f32) -> i32 {
    match dbm {
        d if d > -60.0 => 3,
        d if d > -70.0 => 2,
        d if d > -80.0 => 1,
        _ => 0,
    }
}

fn wifi_rows(w: &net::Wifi) -> Vec<NetRow> {
    w.networks
        .iter()
        .map(|n| NetRow {
            id: n.path.as_str().into(),
            title: n.name.as_str().into(),
            subtitle: match n.status {
                Some(s) => status_line(s),
                None if n.known => "Saved",
                None if n.kind == "open" => "Open",
                None => "",
            }
            .into(),
            level: signal_level(n.dbm),
            secured: n.kind != "open",
            connected: n.connected,
            busy: n.status == Some(Status::Connecting),
            expanded: n.status.is_some(),
            error: matches!(n.status, Some(Status::WrongPassword | Status::Failed)),
        })
        .collect()
}

fn status_line(s: Status) -> &'static str {
    match s {
        Status::Connecting => "Connecting…",
        Status::Connected => "Connected",
        Status::WrongPassword => "Wrong password",
        Status::Failed => "Could not connect",
    }
}

fn bt_rows(b: &net::Bluetooth) -> Vec<NetRow> {
    b.devices
        .iter()
        .map(|d| NetRow {
            id: d.path.as_str().into(),
            title: d.name.as_str().into(),
            subtitle: if d.busy { "Working…" } else if d.connected { "Connected" } else if d.paired { "Paired" } else { "" }.into(),
            level: 0,
            secured: false,
            connected: d.connected,
            busy: d.busy,
            expanded: false,
            error: false,
        })
        .collect()
}

fn wifi_status(w: &net::Wifi) -> &'static str {
    if !w.available {
        "No Wi-Fi device"
    } else if !w.powered {
        "Wi-Fi is off"
    } else if w.scanning && w.networks.is_empty() {
        "Searching…"
    } else if w.connecting {
        "Connecting…"
    } else if w.connected.is_some() {
        "Connected"
    } else {
        "Not connected"
    }
}

fn bt_status(b: &net::Bluetooth) -> &'static str {
    if !b.available {
        "No Bluetooth adapter"
    } else if !b.powered {
        "Bluetooth is off"
    } else if b.discovering {
        "Searching for devices…"
    } else {
        ""
    }
}

fn handle(ui: &SettingsWindow, ev: Event) {
    let b = ui.global::<Backend>();
    match ev {
        Event::Wifi(w) => {
            b.set_wifi_available(w.available);
            b.set_wifi_on(w.powered);
            b.set_wifi_status(wifi_status(&w).into());
            b.set_wifi_rows(ModelRc::new(VecModel::from(wifi_rows(&w))));
        }
        Event::Bluetooth(bt) => {
            b.set_bt_available(bt.available);
            b.set_bt_on(bt.powered);
            b.set_bt_status(bt_status(&bt).into());
            b.set_bt_rows(ModelRc::new(VecModel::from(bt_rows(&bt))));
        }
        Event::AskPassword(name) => b.set_ask_password(name.unwrap_or_default().into()),
        Event::WifiConnected(_) => {} // the network's row says how it went
        Event::BluetoothDone(Some(err)) => b.set_bt_status(err.rsplit(':').next().unwrap_or("").trim().into()),
        Event::BluetoothDone(None) => {}
    }
}

pub fn connect(ui: &SettingsWindow) -> net::Net {
    let weak = ui.as_weak();
    let handle_net = net::start(move |ev| {
        let weak = weak.clone();
        let _ = weak.upgrade_in_event_loop(move |ui| handle(&ui, ev));
    });
    handle_net.refresh();
    handle_net.wifi_scan();

    let b = ui.global::<Backend>();
    let n = handle_net.clone();
    b.on_set_wifi(move |on| n.wifi_power(on));
    let n = handle_net.clone();
    b.on_wifi_tap(move |path| {
        // a connected network is disconnected by tapping it again
        n.wifi_connect(&path);
    });
    let n = handle_net.clone();
    let weak = ui.as_weak();
    b.on_answer_password(move |pw, ok| {
        n.answer(ok.then(|| pw.to_string()));
        // iwd only reports back (connected / failed) once it tried: close the prompt now
        if let Some(ui) = weak.upgrade() {
            let b = ui.global::<Backend>();
            b.set_ask_password("".into());
            if ok {
                b.set_wifi_status("Connecting…".into());
            }
        }
    });
    let n = handle_net.clone();
    b.on_set_bt(move |on| {
        n.bt_power(on);
        n.bt_discover(on);
    });
    let n = handle_net.clone();
    b.on_bt_tap(move |path| n.bt_toggle(&path));
    handle_net
}

/// Searching only runs while its page is open.
pub fn opened(net: &net::Net, page: i32) {
    match page {
        0 => net.wifi_scan(),
        1 => net.bt_discover(true),
        _ => net.bt_discover(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signal_bars() {
        assert_eq!([-40.0, -65.0, -75.0, -90.0].map(signal_level), [3, 2, 1, 0]);
    }
}
