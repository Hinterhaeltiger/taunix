//! Local time as text.

/// `strftime(3)` of the current local time ("%H:%M", "%A, %-d %B", ...).
pub fn strftime(fmt: &str) -> String {
    strftime_at(fmt, unsafe { libc::time(std::ptr::null_mut()) } as i64)
}

/// `strftime(3)` of a local time given in seconds since 1970.
pub fn strftime_at(fmt: &str, t: i64) -> String {
    let fmt = std::ffi::CString::new(fmt).unwrap();
    let mut buf = [0u8; 128];
    unsafe {
        let t = t as _; // time_t (the name is deprecated on musl)
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        let n = libc::strftime(buf.as_mut_ptr() as *mut libc::c_char, buf.len(), fmt.as_ptr(), &tm);
        String::from_utf8_lossy(&buf[..n]).into_owned()
    }
}

/// Minutes since local midnight.
pub fn minute_of_day() -> u32 {
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        (tm.tm_hour * 60 + tm.tm_min) as u32
    }
}
