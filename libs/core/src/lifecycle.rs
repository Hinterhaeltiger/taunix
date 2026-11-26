//! App lifecycle on Taunix: the shell ends apps that have been in the background for a while
//! (SIGTERM, SIGKILL a few seconds later) and keeps them in Recents; tapping one there starts it
//! again with `TAUNIX_RESTORE=1`. Native apps therefore
//!
//! * keep what matters on disk as they go (they can be killed at any time), and
//! * on SIGTERM save their state and exit ([`on_terminate`]);
//! * when started with `TAUNIX_RESTORE=1` ([`restoring`]), come back as they were ([`load_state`]).
use std::path::PathBuf;
use std::time::Duration;

/// Env var set by the shell when it starts an app again from Recents.
pub const RESTORE_ENV: &str = "TAUNIX_RESTORE";
/// What the shell waits for an app to exit after SIGTERM before it sends SIGKILL.
pub const GRACE: Duration = Duration::from_secs(3);

/// Started again from Recents: restore the saved state.
pub fn restoring() -> bool {
    std::env::var_os(RESTORE_ENV).is_some_and(|v| v == "1")
}

/// ~/.local/state/taunix/<app>.json
pub fn state_file(app: &str) -> PathBuf {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| "/tmp".into())).join(".local/state"));
    base.join("taunix").join(format!("{app}.json"))
}

pub fn save_state(app: &str, v: &serde_json::Value) {
    let p = state_file(app);
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if let Err(e) = crate::paths::write_atomic(&p, v.to_string().as_bytes(), Some(0o600)) {
        eprintln!("{app}: saving state: {e}");
    }
}

pub fn load_state(app: &str) -> Option<serde_json::Value> {
    serde_json::from_slice(&std::fs::read(state_file(app)).ok()?).ok()
}

/// Block SIGTERM and SIGINT in this thread and every thread it starts later; they wait for [`on_terminate`].
/// For programs that start threads before they can install the handler: call first thing in `main`.
pub fn block_terminate() -> libc::sigset_t {
    unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, libc::SIGTERM);
        libc::sigaddset(&mut set, libc::SIGINT);
        libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
        set
    }
}

/// Run `f` once SIGTERM (or SIGINT) arrives, then exit. `f` runs on a helper thread: hand it to the
/// UI thread (e.g. `slint::invoke_from_event_loop`) and call `exit` from there when saved. If that
/// does not happen within [`GRACE`] the process exits anyway.
///
/// Call at the very start of `main`, before any other thread exists: the signals are blocked
/// (inherited by every later thread) and taken with sigwait on the helper thread.
pub fn on_terminate(f: impl FnOnce() + Send + 'static) {
    unsafe {
        let set = SigSet(block_terminate());
        std::thread::spawn(move || {
            let set = set;
            let mut sig = 0;
            libc::sigwait(&set.0, &mut sig);
            std::thread::spawn(|| {
                std::thread::sleep(GRACE - Duration::from_millis(500));
                exit();
            });
            f();
        });
    }
}

struct SigSet(libc::sigset_t);
unsafe impl Send for SigSet {}

/// Exit right away (children with PR_SET_PDEATHSIG go along).
pub fn exit() -> ! {
    std::process::exit(0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn state_round_trip() {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("XDG_STATE_HOME", d.path());
        super::save_state("t", &serde_json::json!({ "page": 3 }));
        assert_eq!(super::load_state("t").unwrap()["page"], 3);
        assert!(super::state_file("t").starts_with(d.path()));
    }
}
