//! poweroff / reboot for everyone: root does it itself, the session user asks taunix-hwd (only root may signal init).
//! `ask` also carries the other taunix-hwd requests.
use crate::hwd::{Request, SOCKET};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

/// Ask taunix-hwd. Ok once it said it does it.
pub fn ask(req: Request) -> Result<(), String> {
    let s = UnixStream::connect(SOCKET).map_err(|e| format!("{SOCKET}: {e}"))?;
    let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
    (&s).write_all(req.line().as_bytes()).map_err(|e| e.to_string())?;
    for line in BufReader::new(&s).lines() {
        let line = line.map_err(|e| e.to_string())?;
        if line == "ok" {
            return Ok(());
        }
        if let Some(why) = line.strip_prefix("error") {
            return Err(why.trim().to_string());
        }
        // before it: the state line, events
    }
    Err("taunix-hwd hung up".into())
}

/// The poweroff and reboot programs.
pub fn main(req: Request) -> ! {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if unsafe { libc::geteuid() } == 0 {
        use std::os::unix::process::CommandExt;
        let e = std::process::Command::new(format!("/sbin/{}", req.word())).args(&args).exec();
        eprintln!("{}: /sbin/{}: {e}", req.word(), req.word());
        std::process::exit(1)
    }
    match ask(req) {
        Ok(()) => std::process::exit(0),
        Err(e) => {
            eprintln!("{}: {e}", req.word());
            std::process::exit(1)
        }
    }
}
