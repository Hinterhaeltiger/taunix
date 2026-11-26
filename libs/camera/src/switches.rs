//! The camera cover and the microphone/camera switch, from taunix-hwd (the session cannot read /dev/input).
use crate::Shared;
use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::time::Duration;
use taunix_system::hwd::{Event, State, SOCKET};

fn apply(sh: &Shared, f: impl FnOnce(&mut crate::Flags)) {
    let mut g = sh.0.lock().unwrap();
    f(&mut g);
    sh.1.notify_all();
}

/// Read where the switches are now, then follow them on a thread. Without taunix-hwd (the PC) both count as open.
/// Returns the connection so dropping the viewfinder can end the thread.
pub fn follow(sh: &Arc<Shared>) -> Option<UnixStream> {
    let s = UnixStream::connect(SOCKET).ok()?;
    let _ = s.set_read_timeout(Some(Duration::from_millis(500)));
    let mut r = BufReader::new(s.try_clone().ok()?);
    let mut line = String::new();
    if r.read_line(&mut line).is_ok() {
        if let Some(st) = State::parse(&line) {
            apply(sh, |f| {
                f.cover = st.cover.unwrap_or(false);
                f.off = st.mute.unwrap_or(false);
            });
        }
    }
    let _ = s.set_read_timeout(None);
    let sh = sh.clone();
    let _ = std::thread::Builder::new().name("camera-switches".into()).spawn(move || {
        for line in r.lines().map_while(Result::ok) {
            match Event::parse(&line) {
                Some(Event::Cover(c)) => apply(&sh, |f| f.cover = c),
                Some(Event::Mute(m)) => apply(&sh, |f| f.off = m),
                _ => {}
            }
        }
    });
    Some(s)
}
