//! TV: a remote pairs by itself. While no remote or keyboard is connected, Bluetooth looks for one held in pairing
//! mode and pairs it (taunix-net's autopair); there is no touch screen to do that in Settings with.
use std::time::Duration;

const POLL: Duration = Duration::from_secs(3);

pub fn start() {
    if !crate::osk::tv() {
        return;
    }
    let spawned = std::thread::Builder::new().name("taunix-remotes".into()).spawn(|| {
        // the agents stay with Settings: a remote pairs without one (it shows no code)
        let net = taunix_net::start_with(false, |_| {});
        let mut on = None;
        loop {
            let want = !taunix_core::hw::remote_or_keyboard_present();
            if on != Some(want) {
                eprintln!("taunix-shell: {}", if want { "no remote: pairing one held in pairing mode" } else { "remote connected" });
                net.bt_auto_input(want);
                on = Some(want);
            }
            std::thread::sleep(POLL);
        }
    });
    if let Err(e) = spawned {
        eprintln!("taunix-shell: remotes: {e}");
    }
}
