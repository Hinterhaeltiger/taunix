//! Device side of a `control` request: read input lines from the PC, inject them, and send a
//! screen JPEG whenever the PC asks for one.
use super::command::{self, Command};
use super::device::Device;
use crate::proto::{self, read_frame, write_frame, Kind};
use std::io;
use std::net::TcpStream;
use std::process::{Command as Process, Stdio};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

/// The shell looks here to know that someone is typing remotely (no on-screen keyboard then).
const ACTIVE_FILE: &str = "/tmp/tdt-control.pid";

type Out = Arc<Mutex<TcpStream>>;

fn send(out: &Out, kind: Kind, payload: &[u8]) -> io::Result<()> {
    write_frame(&mut *out.lock().unwrap(), kind, payload)
}

fn capture() -> Result<Vec<u8>, String> {
    let o = Process::new("grim")
        .args(["-t", "jpeg", "-q", "70", "-"])
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("grim: {e}"))?;
    if o.status.success() {
        Ok(o.stdout)
    } else {
        Err(String::from_utf8_lossy(&o.stderr).trim().to_string())
    }
}

/// Answers `frame` requests one at a time; requests that arrive during a capture count once.
fn frame_thread(out: Out, wanted: mpsc::Receiver<()>) {
    while wanted.recv().is_ok() {
        while wanted.try_recv().is_ok() {}
        let sent = match capture() {
            Ok(jpeg) => send(&out, Kind::Data, &jpeg),
            Err(e) => send(&out, Kind::Err, format!("{e}\n").as_bytes()),
        };
        if sent.is_err() {
            return;
        }
    }
}

pub fn run(mut stream: TcpStream, out: Out) -> io::Result<()> {
    let mut device = match Device::new() {
        Ok(d) => d,
        Err(e) => {
            send(&out, Kind::Err, format!("{e}\n").as_bytes())?;
            return send(&out, Kind::Exit, &proto::exit_payload(1));
        }
    };
    let _ = std::fs::write(ACTIVE_FILE, std::process::id().to_string());
    let (want_frame, wanted) = mpsc::channel();
    let frames = thread::spawn({
        let out = out.clone();
        move || frame_thread(out, wanted)
    });
    // ends when the PC closes the connection
    while let Ok((kind, payload)) = read_frame(&mut stream) {
        match kind {
            Kind::Stdin => {
                for line in String::from_utf8_lossy(&payload).lines() {
                    match command::parse(line) {
                        Ok(Command::Frame) => {
                            let _ = want_frame.send(());
                        }
                        Ok(c) => {
                            if let Err(e) = device.apply(&c) {
                                send(&out, Kind::Err, format!("{line}: {e}\n").as_bytes())?;
                            }
                        }
                        Err(e) => send(&out, Kind::Err, format!("{line}: {e}\n").as_bytes())?,
                    }
                }
            }
            Kind::Eof => break,
            _ => {}
        }
    }
    drop(want_frame);
    let _ = std::fs::remove_file(ACTIVE_FILE);
    drop(device); // lifts held keys and buttons
    let _ = frames.join();
    Ok(())
}
