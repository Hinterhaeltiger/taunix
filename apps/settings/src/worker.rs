//! Slow things (wallpaper rendering, shell commands) never run on the UI thread.
pub fn spawn(f: impl FnOnce() + Send + 'static) {
    std::thread::spawn(f);
}
