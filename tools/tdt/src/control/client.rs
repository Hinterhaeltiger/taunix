//! The PC's end of a control connection: sending commands.
use super::command::Command;
use crate::proto::{write_frame, Kind};
use std::io::{self, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

/// Cheap to clone: every clone writes to the same connection.
#[derive(Clone)]
pub struct Sender(Arc<Mutex<TcpStream>>);

impl Sender {
    pub fn new(stream: TcpStream) -> Sender {
        Sender(Arc::new(Mutex::new(stream)))
    }

    pub fn start(&self) -> io::Result<()> {
        write_frame(&mut *self.0.lock().unwrap(), Kind::Req, b"control\n")
    }

    pub fn send(&self, c: &Command) -> io::Result<()> {
        write_frame(&mut *self.0.lock().unwrap(), Kind::Stdin, format!("{c}\n").as_bytes())
    }

    pub fn close(&self) {
        let mut s = self.0.lock().unwrap();
        let _ = write_frame(&mut *s, Kind::Eof, b"");
        let _ = s.flush();
    }
}
