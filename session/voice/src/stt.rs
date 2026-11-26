//! Speech recognition: whisper.cpp through csrc/stt.c. A loaded model is one `Stt`; dropping it
//! frees the model and its buffers (the daemon unloads it while the language model runs).
use std::path::Path;

#[cfg(stt)]
mod ffi {
    use std::os::raw::{c_char, c_float, c_int, c_void};
    extern "C" {
        pub fn stt_load(path: *const c_char) -> *mut c_void;
        pub fn stt_free(ctx: *mut c_void);
        pub fn stt_run(ctx: *mut c_void, pcm: *const c_float, n: c_int, threads: c_int, lang: *const c_char, audio_ctx: c_int, out: *mut c_char, cap: c_int) -> c_int;
    }
}

pub struct Stt {
    #[cfg(stt)]
    ctx: *mut std::os::raw::c_void,
}

// the context is only used from the thread that owns the Stt
unsafe impl Send for Stt {}

impl Stt {
    #[cfg(stt)]
    pub fn load(model: &Path) -> Result<Stt, String> {
        let p = std::ffi::CString::new(model.as_os_str().as_encoded_bytes()).map_err(|e| e.to_string())?;
        let ctx = unsafe { ffi::stt_load(p.as_ptr()) };
        if ctx.is_null() {
            return Err(format!("could not load {}", model.display()));
        }
        Ok(Stt { ctx })
    }

    #[cfg(not(stt))]
    pub fn load(_model: &Path) -> Result<Stt, String> {
        Err("built without speech recognition".into())
    }

    /// 16 kHz mono samples in -1..1 -> text.
    #[cfg(stt)]
    pub fn run(&mut self, pcm: &[f32], threads: usize, lang: &str) -> Result<String, String> {
        // encoder window fitted to the clip (+1 s): much faster than the full 30 s for short questions
        let secs = pcm.len() as f32 / 16000.0;
        let audio_ctx = (((secs + 1.0) * 50.0) as i32).clamp(64, 1500);
        let lang = std::ffi::CString::new(lang).unwrap();
        let mut out = vec![0u8; 4096];
        let n = unsafe { ffi::stt_run(self.ctx, pcm.as_ptr(), pcm.len() as i32, threads as i32, lang.as_ptr(), audio_ctx, out.as_mut_ptr().cast(), out.len() as i32) };
        if n < 0 {
            return Err("speech recognition failed".into());
        }
        out.truncate(n as usize);
        Ok(String::from_utf8_lossy(&out).trim().to_string())
    }

    #[cfg(not(stt))]
    pub fn run(&mut self, _pcm: &[f32], _threads: usize, _lang: &str) -> Result<String, String> {
        Err("built without speech recognition".into())
    }
}

#[cfg(stt)]
impl Drop for Stt {
    fn drop(&mut self) {
        unsafe { ffi::stt_free(self.ctx) };
    }
}

/// Whisper's markers for "nothing said" ([BLANK_AUDIO], (silence), [Music], ...) and stray punctuation.
pub fn clean(text: &str) -> String {
    let mut out = String::new();
    let (mut depth, mut star) = (0i32, false);
    for c in text.chars() {
        match c {
            '[' | '(' => depth += 1,
            ']' | ')' => depth = (depth - 1).max(0),
            '*' => star = !star,
            _ if depth == 0 && !star => out.push(c),
            _ => {}
        }
    }
    let t = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().any(|c| c.is_alphanumeric()) { t } else { String::new() }
}

#[cfg(test)]
mod tests {
    #[test]
    fn markers_are_dropped() {
        assert_eq!(super::clean(" [BLANK_AUDIO]"), "");
        assert_eq!(super::clean("(wind blowing) ."), "");
        assert_eq!(super::clean(" What is the  time? [Music]"), "What is the time?");
        assert_eq!(super::clean("*cough* Hello"), "Hello");
    }
}
