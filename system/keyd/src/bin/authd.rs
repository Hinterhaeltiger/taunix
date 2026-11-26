//! taunix-authd: signs proofs that the user entered the right passcode, and decides rooted debugging. Runs as root;
//! its signing key and its own copy of the passcode (in /data/keys/authd, root only) are out of reach of the user's
//! programs, so nobody else can make a proof or turn rooted debugging on.
//!
//! Serving (`taunix-authd`) on /run/taunix-authd.sock, one request per connection, answered only for the shell
//! (/proc/PID/exe is taunix-shell, non-dumpable, untraced, only trusted code mapped) and Settings (the same checks).
//! The service says `ready` once the caller is checked; the request must come after that, from that process
//! (verify::request). It is the only holder of the passcode:
//!   status                         shell, Settings: `none` or `set LENGTH WAIT`
//!   check CODE                     shell, Settings: `ok` when it is the passcode (lock screen, app lock)
//!   attest PURPOSE NONCE CODE      shell: a signed token when the code is right (see taunix_core::attest)
//!   passcode OLD|- NEW|-           shell, Settings: set / change / remove the passcode (the old one when one is
//!                                  set; the first one without: see TODO, presence proof for the first passcode)
//!   rootdebug on CODE|- KEY...     shell: rooted debugging for these computers (release: one, with the passcode)
//!   rootdebug off|keep|status      shell: off; debug builds: keep it after a restart; on / off / pending
//!   factory-reset CODE|-           shell: erase the user partition at the next start and restart now (`-` only when
//!                                  no passcode is set); the marker is for taunix-datamount
//! Answers: a token or `ok`, or `wrong`, `wait SECONDS`, `short`, `nopasscode`, `refused`. Wrong codes make the
//! service wait longer and longer (guard.rs), also across restarts. It starts and stops tdtd --root (OpenRC
//! service tdtd-root) itself and writes what that reads (taunix_core::rootdebug).
//!
//! For programs and scripts (any user):
//!   taunix-authd pubkey                      the public key (hex)
//!   taunix-authd request PURPOSE             asks the user (the shell shows the passcode screen), checks and prints the token
//!   taunix-authd verify TOKEN PURPOSE NONCE  checks a token (exit status 0 = valid)
use ed25519_dalek::{Signer, SigningKey};
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use taunix_core::attest;
use taunix_core::passcode;
use taunix_core::rootdebug;
use taunix_keyd::guard::{other, Guard, Refusal};
use taunix_keyd::verify::{self, verify};

struct Conf {
    dir: PathBuf,
    socket: PathBuf,
    public: PathBuf,
    /// where older systems kept the passcode (imported once)
    passcode_dir: PathBuf,
    shell: PathBuf,
    settings: PathBuf,
    run: PathBuf,
    /// factory reset: taunix-datamount formats /data when this is there
    reset: PathBuf,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Peer {
    Shell,
    Settings,
}

/// What to do with tdtd --root after an answer.
#[derive(PartialEq, Debug)]
enum Act {
    None,
    Start,
    Stop,
    /// restart the device (factory reset)
    Reboot,
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(String::as_str) {
        Some("pubkey") => match attest::public_key() {
            Ok(k) => println!("{}", hex::encode(k)),
            Err(e) => fail(&e),
        },
        Some("request") => {
            let purpose = a.get(1).map(String::as_str).unwrap_or("");
            let nonce = attest::new_nonce();
            match attest::request(purpose, &nonce).and_then(|t| attest::verify(&t, purpose, &nonce).map(|_| t)) {
                Ok(t) => println!("{t}"),
                Err(e) => fail(&e),
            }
        }
        Some("verify") if a.len() == 4 => match attest::verify(&a[1], &a[2], &a[3]) {
            Ok(p) => println!("valid: user {} for {}, until {}", p.uid, p.purpose, p.expires),
            Err(e) => fail(&e),
        },
        _ => {
            let mut c = Conf {
                dir: "/data/keys/authd".into(),
                socket: attest::SERVICE_SOCKET.into(),
                public: attest::PUBLIC_KEY_FILE.into(),
                passcode_dir: "/home/pad/.config/taunix".into(),
                shell: "/usr/local/bin/taunix-shell".into(),
                settings: "/usr/local/bin/taunix-settings".into(),
                run: rootdebug::FILE.into(),
                reset: "/data/.factory-reset".into(),
            };
            let mut i = 0;
            while i < a.len() {
                let v = a.get(i + 1).cloned().unwrap_or_default();
                match a[i].as_str() {
                    "--dir" => c.dir = v.into(),
                    "--socket" => c.socket = v.into(),
                    "--pub" => c.public = v.into(),
                    "--passcode-dir" => c.passcode_dir = v.into(),
                    "--shell" => c.shell = v.into(),
                    "--settings" => c.settings = v.into(),
                    "--run" => c.run = v.into(),
                    "--reset-marker" => c.reset = v.into(),
                    x => {
                        eprintln!("taunix-authd: unknown argument {x}");
                        std::process::exit(2);
                    }
                }
                i += 2;
            }
            if let Err(e) = serve(&c) {
                fail(&e.to_string());
            }
        }
    }
}

fn fail(e: &str) -> ! {
    eprintln!("taunix-authd: {e}");
    std::process::exit(1)
}

/// The signing key, made on first start.
fn signing_key(dir: &Path) -> std::io::Result<SigningKey> {
    std::fs::create_dir_all(dir)?;
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    let p = dir.join("seed");
    if let Ok(b) = std::fs::read(&p) {
        if let Ok(s) = <[u8; 32]>::try_from(b.as_slice()) {
            return Ok(SigningKey::from_bytes(&s));
        }
    }
    let mut seed = [0u8; 32];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut seed)?;
    let tmp = dir.join(".seed.tmp");
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&tmp)?;
        f.write_all(&seed)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, &p)?;
    Ok(SigningKey::from_bytes(&seed))
}

fn guard(c: &Conf) -> Guard {
    Guard::new(c.dir.clone(), c.run.clone(), taunix_core::DEBUG_BUILD)
}

/// tdtd --root (OpenRC service tdtd-root, not in any runlevel). False when it failed.
fn root_service(act: &Act) -> bool {
    let verb = match act {
        Act::None => return true,
        Act::Start => "start",
        Act::Stop => "stop",
        Act::Reboot => {
            unsafe { libc::sync() };
            if let Err(e) = std::process::Command::new("/sbin/reboot").status() {
                eprintln!("taunix-authd: reboot: {e}");
            }
            return true;
        }
    };
    match std::process::Command::new("/sbin/rc-service").args(["tdtd-root", verb]).stdin(std::process::Stdio::null()).status() {
        Ok(s) if s.success() => true,
        Ok(s) => {
            eprintln!("taunix-authd: tdtd-root {verb}: {s}");
            false
        }
        Err(e) => {
            eprintln!("taunix-authd: tdtd-root {verb}: {e}");
            false
        }
    }
}

/// Wait up to `ms` for a connection (so a running out rooted debugging is noticed without one).
fn readable(l: &UnixListener, ms: i32) -> bool {
    let mut p = libc::pollfd { fd: l.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    unsafe { libc::poll(&mut p, 1, ms) > 0 }
}

fn serve(c: &Conf) -> std::io::Result<()> {
    unsafe { libc::umask(0o077) };
    let key = signing_key(&c.dir)?;
    std::fs::write(&c.public, hex::encode(key.verifying_key().to_bytes()))?;
    std::fs::set_permissions(&c.public, std::fs::Permissions::from_mode(0o644))?;
    let g = guard(c);
    g.start();
    g.import(&c.passcode_dir);
    eprintln!("taunix-authd: {} build", taunix_core::build_type());
    let _ = std::fs::remove_file(&c.socket);
    let l = UnixListener::bind(&c.socket)?;
    // anyone may connect; only the shell and Settings are answered
    std::fs::set_permissions(&c.socket, std::fs::Permissions::from_mode(0o666))?;
    eprintln!("taunix-authd: serving on {}", c.socket.display());
    loop {
        if g.expire(rootdebug::boot_now()) {
            eprintln!("taunix-authd: rooted debugging ran out");
            root_service(&Act::Stop);
        }
        if !readable(&l, 30_000) {
            continue;
        }
        let Ok((mut s, _)) = l.accept() else { continue };
        s.set_write_timeout(Some(Duration::from_secs(2))).ok();
        let (reply, act) = match answer(c, &g, &key, &s) {
            Ok(r) => r,
            Err(Refusal::Other(e)) => {
                eprintln!("taunix-authd: refused: {e}");
                (Refusal::Other(e).reply(), Act::None)
            }
            Err(r) => (r.reply(), Act::None),
        };
        // the start before the answer: the shell says so when the root daemon did not start
        let reply = if act == Act::Start && !root_service(&act) {
            g.off();
            "failed".to_string()
        } else {
            reply
        };
        let _ = writeln!(s, "{reply}");
        drop(s);
        if act != Act::Start {
            root_service(&act);
        }
    }
}

fn answer(c: &Conf, g: &Guard, key: &SigningKey, s: &UnixStream) -> Result<(String, Act), Refusal> {
    // the whole request in 2 s: a slow caller cannot hold up everybody else
    let deadline = Instant::now() + Duration::from_secs(2);
    let (who, uid, line) = verify::request(s, 4096, deadline, |pid| match verify(pid, &c.shell) {
        Ok(()) => Ok(Peer::Shell),
        Err(e) => match verify(pid, &c.settings) {
            Ok(()) => Ok(Peer::Settings),
            Err(_) => Err(format!("pid {pid}: {e}")),
        },
    })
    .map_err(other)?;
    handle(c, g, key, who, uid, &line, attest::now())
}

fn code_arg(v: &str) -> Option<&str> {
    (v != "-").then_some(v)
}

fn handle(c: &Conf, g: &Guard, key: &SigningKey, who: Peer, uid: u32, line: &str, now: u64) -> Result<(String, Act), Refusal> {
    let f: Vec<&str> = line.split(' ').collect();
    match (who, &f[..]) {
        (_, ["status"]) => {
            let st = match passcode::length_in(&g.dir) {
                Some(length) if g.has_passcode() => taunix_core::authd::Status::Set { length, wait: g.wait(now) },
                _ if g.has_passcode() => taunix_core::authd::Status::Set { length: 0, wait: g.wait(now) },
                _ => taunix_core::authd::Status::None,
            };
            Ok((st.render(), Act::None))
        }
        (_, ["check", code]) => g.check(code, now).map(|()| ("ok".into(), Act::None)),
        (Peer::Shell, ["attest", ..]) => sign_for(g, key, uid, line, now).map(|t| (t, Act::None)),
        (_, ["passcode", old, new]) => {
            g.set_passcode(code_arg(old), code_arg(new), now)?;
            eprintln!("taunix-authd: passcode {}", if *new == "-" { "removed" } else { "set" });
            // release: without a passcode there is no rooted debugging
            let act = if *new == "-" && !g.debug { Act::Stop } else { Act::None };
            Ok(("ok".into(), act))
        }
        (Peer::Shell, ["rootdebug", "on", code, keys @ ..]) => {
            let keys: Vec<String> = keys.iter().map(|k| k.to_string()).collect();
            let a = g.on(code_arg(code), &keys, now, rootdebug::boot_now())?;
            eprintln!("taunix-authd: rooted debugging on for {} computer(s){}", a.keys.len(), if a.expires > 0 { format!(", until {}", a.expires) } else { String::new() });
            Ok(("ok".into(), Act::Start))
        }
        (Peer::Shell, ["rootdebug", "off"]) => {
            g.off();
            eprintln!("taunix-authd: rooted debugging off");
            Ok(("ok".into(), Act::Stop))
        }
        (Peer::Shell, ["rootdebug", "keep"]) => {
            g.keep()?;
            eprintln!("taunix-authd: rooted debugging kept after the restart");
            Ok(("ok".into(), Act::Start))
        }
        (Peer::Shell, ["rootdebug", "status"]) => Ok((g.status(rootdebug::boot_now()).into(), Act::None)),
        (Peer::Shell, ["factory-reset", code]) => {
            match (g.has_passcode(), code_arg(code)) {
                (true, Some(code)) => g.check(code, now)?,
                (true, None) => return Err(Refusal::Wrong),
                (false, Some(_)) => return Err(Refusal::NoPasscode),
                (false, None) => {}
            }
            std::fs::write(&c.reset, "").map_err(other)?;
            eprintln!("taunix-authd: factory reset: erasing the user partition at the next start");
            Ok(("ok".into(), Act::Reboot))
        }
        _ => Err(other(format!("bad request from {who:?}"))),
    }
}

/// `attest PURPOSE NONCE CODE` from user `uid`.
fn sign_for(g: &Guard, key: &SigningKey, uid: u32, line: &str, now: u64) -> Result<String, Refusal> {
    let f: Vec<&str> = line.split(' ').collect();
    let ["attest", purpose, nonce, code] = f[..] else { return Err(other("bad request")) };
    if !attest::purpose_ok(purpose) || !attest::nonce_ok(nonce) {
        return Err(other("bad purpose or nonce"));
    }
    g.check(code, now)?;
    let issued = attest::now();
    let expires = issued + attest::LIFETIME;
    let sig = key.sign(attest::message(uid, purpose, nonce, issued, expires).as_bytes());
    Ok(attest::token(uid, purpose, nonce, issued, expires, &sig.to_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (tempfile::TempDir, Conf, Guard) {
        let d = tempfile::tempdir().unwrap();
        let c = Conf {
            dir: d.path().join("authd"),
            socket: "".into(),
            public: "".into(),
            passcode_dir: d.path().join("user"),
            shell: "".into(),
            settings: "".into(),
            run: d.path().join("rootdebug"),
            reset: d.path().join("factory-reset"),
        };
        std::fs::create_dir_all(&c.dir).unwrap();
        std::fs::create_dir_all(&c.passcode_dir).unwrap();
        let g = Guard::new(c.dir.clone(), c.run.clone(), false);
        (d, c, g)
    }

    #[test]
    fn right_code_gives_a_token_that_verifies_wrong_code_does_not() {
        let (_d, c, g) = setup();
        let key = SigningKey::from_bytes(&[9u8; 32]);
        let nonce = "ab".repeat(16);
        // no passcode: no proofs
        assert_eq!(sign_for(&g, &key, 1000, &format!("attest vault.open {nonce} 123456"), 0).err(), Some(Refusal::NoPasscode));
        handle(&c, &g, &key, Peer::Settings, 1000, "passcode - 123456", 0).unwrap();
        let t = sign_for(&g, &key, 1000, &format!("attest vault.open {nonce} 123456"), 0).ok().unwrap();
        let pk = key.verifying_key().to_bytes();
        assert!(attest::verify_with(&pk, &t, "vault.open", &nonce, attest::now()).is_ok());
        assert_eq!(sign_for(&g, &key, 1000, &format!("attest vault.open {nonce} 123457"), 0).err(), Some(Refusal::Wrong));
        assert!(matches!(sign_for(&g, &key, 1000, "attest Vault x 1", 0), Err(Refusal::Other(_))));
    }

    #[test]
    fn the_user_file_never_counts_and_checks_are_counted() {
        let (_d, c, g) = setup();
        let key = SigningKey::from_bytes(&[9u8; 32]);
        let h = |who, line: &str| handle(&c, &g, &key, who, 1000, line, 0);
        // the user's programs may write their file: it is not a passcode
        passcode::set_in(&c.passcode_dir, Some("111111")).unwrap();
        assert_eq!(h(Peer::Shell, "check 111111").err(), Some(Refusal::NoPasscode));
        assert_eq!(h(Peer::Shell, "status").unwrap().0, "none");
        h(Peer::Settings, "passcode - 246810").unwrap();
        assert_eq!(h(Peer::Shell, "status").unwrap().0, "set 6 0");
        assert_eq!(h(Peer::Shell, "check 246810").unwrap().0, "ok");
        assert_eq!(h(Peer::Settings, "check 111111").err(), Some(Refusal::Wrong));
        // five wrong in a row: a delay (also in the status), also for the right code
        for _ in 0..3 {
            assert_eq!(h(Peer::Shell, "check 000000").err(), Some(Refusal::Wrong));
        }
        assert_eq!(h(Peer::Shell, "check 000000").err(), Some(Refusal::Wait(30)));
        assert_eq!(h(Peer::Shell, "status").unwrap().0, "set 6 30");
        assert!(matches!(h(Peer::Shell, "check 246810"), Err(Refusal::Wait(_))));
    }

    #[test]
    fn requests_by_peer_and_build_type() {
        let (_d, c, g) = setup();
        let key = SigningKey::from_bytes(&[9u8; 32]);
        let k = "ab".repeat(32);
        let h = |g: &Guard, who, line: &str| handle(&c, g, &key, who, 1000, line, 100);
        // only the shell turns rooted debugging on or off, or asks for proofs
        assert!(matches!(h(&g, Peer::Settings, &format!("rootdebug on 123456 {k}")), Err(Refusal::Other(_))));
        assert!(matches!(h(&g, Peer::Settings, "rootdebug off"), Err(Refusal::Other(_))));
        assert!(matches!(h(&g, Peer::Settings, &format!("attest a.b {} 123456", "ab".repeat(16))), Err(Refusal::Other(_))));
        // release: the passcode first, 6+ digits, the right one
        assert_eq!(h(&g, Peer::Shell, &format!("rootdebug on - {k}")).err(), Some(Refusal::NoPasscode));
        assert_eq!(h(&g, Peer::Settings, "passcode - 1234").unwrap().0, "ok");
        assert_eq!(h(&g, Peer::Shell, &format!("rootdebug on 1234 {k}")).err(), Some(Refusal::Short));
        assert_eq!(h(&g, Peer::Settings, "passcode 9999 123456").err(), Some(Refusal::Wrong));
        assert_eq!(h(&g, Peer::Shell, "passcode 1234 123456").unwrap().0, "ok");
        assert_eq!(h(&g, Peer::Shell, &format!("rootdebug on 654321 {k}")).err(), Some(Refusal::Wrong));
        assert_eq!(h(&g, Peer::Shell, &format!("rootdebug on 123456 {k}")).unwrap(), ("ok".into(), Act::Start));
        assert_eq!(h(&g, Peer::Shell, "rootdebug status").unwrap().0, "on");
        assert!(matches!(h(&g, Peer::Shell, "rootdebug keep"), Err(Refusal::Other(_))));
        // removing the passcode stops it
        assert_eq!(h(&g, Peer::Settings, "passcode 123456 -").unwrap(), ("ok".into(), Act::Stop));
        assert_eq!(h(&g, Peer::Shell, "rootdebug status").unwrap().0, "off");
        // debug: a tap is enough, for every allowed computer, kept after a restart
        let dbg = Guard::new(c.dir.clone(), c.run.clone(), true);
        let k2 = "cd".repeat(32);
        assert_eq!(h(&dbg, Peer::Shell, &format!("rootdebug on - {k} {k2}")).unwrap(), ("ok".into(), Act::Start));
        std::fs::remove_file(&c.run).unwrap();
        assert_eq!(h(&dbg, Peer::Shell, "rootdebug status").unwrap().0, "pending");
        assert_eq!(h(&dbg, Peer::Shell, "rootdebug keep").unwrap(), ("ok".into(), Act::Start));
        assert_eq!(rootdebug::read_in(&c.run).unwrap().keys, vec![k, k2]);
        assert_eq!(h(&dbg, Peer::Shell, "rootdebug off").unwrap(), ("ok".into(), Act::Stop));
        assert_eq!(h(&dbg, Peer::Shell, "rootdebug status").unwrap().0, "off");
    }

    #[test]
    fn factory_reset() {
        let (_d, c, g) = setup();
        let key = SigningKey::from_bytes(&[9u8; 32]);
        let uid = 1000;
        let h = |who, line: &str| handle(&c, &g, &key, who, uid, line, 100);
        // only the shell
        assert!(matches!(h(Peer::Settings, "factory-reset -"), Err(Refusal::Other(_))));
        assert!(!c.reset.exists());
        // no passcode: `-` is enough, a code is not
        assert_eq!(h(Peer::Shell, "factory-reset 123456").err(), Some(Refusal::NoPasscode));
        assert_eq!(h(Peer::Shell, "factory-reset -").unwrap(), ("ok".into(), Act::Reboot));
        assert!(c.reset.exists());
        std::fs::remove_file(&c.reset).unwrap();
        // with a passcode: only the right one
        h(Peer::Settings, "passcode - 123456").unwrap();
        assert_eq!(h(Peer::Shell, "factory-reset -").err(), Some(Refusal::Wrong));
        assert_eq!(h(Peer::Shell, "factory-reset 654321").err(), Some(Refusal::Wrong));
        assert!(!c.reset.exists());
        assert_eq!(h(Peer::Shell, "factory-reset 123456").unwrap().1, Act::Reboot);
        std::fs::remove_file(&c.reset).unwrap();
        h(Peer::Settings, "passcode 123456 246810").unwrap();
        assert_eq!(h(Peer::Shell, "factory-reset 123456").err(), Some(Refusal::Wrong));
        // wrong codes count: after enough of them even the right one waits
        for _ in 0..4 {
            let _ = h(Peer::Shell, "factory-reset 000000");
        }
        assert!(matches!(h(Peer::Shell, "factory-reset 246810"), Err(Refusal::Wait(_))));
        assert!(!c.reset.exists());
        assert_eq!(handle(&c, &g, &key, Peer::Shell, uid, "factory-reset 246810", 100_000).unwrap().1, Act::Reboot);
        assert!(c.reset.exists());
    }
}
