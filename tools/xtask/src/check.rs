//! Sanity-check a built image without booting it (debugfs reads the ext4 file).
use crate::config::Config;
use crate::programs::is_static;
use crate::run::{say, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

const PRESENT: &str = "
    /init /usr/local/sbin/taunix-firstboot /usr/local/sbin/taunix-datamount /usr/local/sbin/taunix-usb
    /usr/local/sbin/taunix-flash /usr/local/sbin/taunix-hwd /usr/local/sbin/resolvconf /usr/local/bin/poweroff
    /usr/local/bin/reboot /usr/local/bin/taunix-shell /usr/local/bin/taunix-settings /usr/local/bin/taunix-setup
    /usr/local/bin/taunix-chat /usr/local/bin/taunix-voice /usr/share/taunix/voice/hey_jarvis_v0.1.onnx
    /usr/local/share/applications/taunix-chat.desktop /usr/bin/llama-server /usr/local/bin/tdtd /etc/.firstboot
    /etc/taunix-build /etc/inittab /etc/fstab /usr/share/taunix/device.toml /etc/xdg/labwc/rc.xml /sbin/init
    /usr/bin/labwc /usr/bin/amixer /lib/apk/db/scripts.tar.gz /etc/wireplumber/wireplumber.conf.d/10-taunix.conf
    /usr/share/alsa/ucm2/ucm.conf /usr/local/share/taunix/os-release /etc/init.d/taunix-hwd /etc/init.d/tdtd-root
    /etc/init.d/taunix-keyd /usr/local/sbin/taunix-keyd /etc/init.d/taunix-authd /usr/local/sbin/taunix-authd
    /etc/init.d/taunix-splash /usr/local/sbin/taunix-splash /usr/local/bin/taunix-webview /usr/bin/pipewire
    /usr/bin/wireplumber /usr/lib/spa-0.2/bluez5/libspa-bluez5.so /etc/bluetooth/main.conf
    /usr/local/bin/taunix-castd /usr/bin/shairport-sync";

const EXECUTABLE: &str = "
    /init /usr/local/sbin/taunix-firstboot /usr/local/sbin/taunix-datamount /usr/local/sbin/taunix-usb
    /usr/local/sbin/taunix-flash /usr/local/sbin/taunix-hwd /usr/local/sbin/resolvconf /usr/local/bin/poweroff
    /usr/local/bin/reboot";

/// the shell scripts the system services replaced, doas, Flatpak, macropad, the fixed audio nodes
const GONE: &str = "
    /usr/local/sbin/firstboot /usr/local/sbin/data-mount /usr/local/sbin/usb-gadget /usr/local/sbin/taunix-audio
    /usr/local/sbin/taunix-factory-reset /etc/init.d/taunix-audio /etc/pipewire/pipewire.conf.d/10-taunix-speaker.conf
    /etc/pipewire/pipewire.conf.d/11-taunix-mic.conf /etc/doas.d /usr/bin/doas /usr/bin/flatpak /usr/bin/bazaar
    /usr/local/share/taunix/flathub.flatpakrepo /opt/macropad /usr/local/bin/macropad
    /usr/local/share/applications/macropad.desktop";

/// the ways in of debug builds, and their tools (packages.txt @debug, debug-only apps)
const DEBUG_ONLY: &str = "
    /root/.ssh/authorized_keys /usr/sbin/sshd /etc/init.d/tdtd /bin/bbsuid /usr/local/bin/taunix-gallery
    /usr/local/share/applications/taunix-gallery.desktop /usr/libexec/libinput/libinput-debug-events /usr/bin/evtest
    /usr/bin/wayland-info /usr/bin/fastfetch /usr/bin/wlr-randr /usr/bin/firefox
    /usr/bin/spotifyd";

/// the programs that act on the build type carry it (taunix_core::build_type, tdtd)
const TYPED: &str = "/usr/local/sbin/taunix-authd /usr/local/bin/taunix-shell /usr/local/bin/taunix-settings /usr/local/bin/tdtd";

struct Image(PathBuf);

impl Image {
    /// debugfs says nothing useful in its exit status: its output counts
    fn ask(&self, request: &str) -> String {
        let o = Command::new("debugfs").arg("-R").arg(request).arg(&self.0).output();
        o.map_or_else(|_| String::new(), |o| String::from_utf8_lossy(&o.stdout).into_owned())
    }

    fn has(&self, path: &str) -> bool {
        self.ask(&format!("stat {path}")).lines().any(|l| l.starts_with("Inode:"))
    }

    fn dump(&self, path: &str, to: &Path) -> Vec<u8> {
        let _ = std::fs::remove_file(to);
        self.ask(&format!("dump {path} {}", to.display()));
        std::fs::read(to).unwrap_or_default()
    }
}

/// "Mode:  0755": everything for the owner, read and execute for others
fn executable(stat: &str) -> bool {
    let Some(mode) = stat.split("Mode:").nth(1).and_then(|s| s.split_whitespace().next()) else { return false };
    let d: Vec<char> = mode.trim_start_matches('0').chars().collect();
    d.len() == 3 && d[0] == '7' && d[2] == '5'
}

/// Every file below `dir`, relative to it.
fn files(dir: &Path, below: &Path, out: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        match e.file_type() {
            Ok(t) if t.is_dir() => files(&e.path(), below, out),
            Ok(t) if t.is_file() => out.extend(e.path().strip_prefix(below).ok().map(|p| p.to_string_lossy().into_owned())),
            _ => {}
        }
    }
}

fn contains(data: &[u8], what: &str) -> bool {
    data.windows(what.len()).any(|w| w == what.as_bytes())
}

pub fn image(c: &Config) -> Result<()> {
    let path = c.rootfs("img");
    if !path.is_file() {
        return Err(format!("no {} (run cargo xtask rootfs)", path.display()));
    }
    say(&format!("check {}", path.display()));
    let img = Image(path);
    let tmp = c.base.join("xtask-check.tmp");
    let kind = c.build_type();
    let mut bad: Vec<String> = Vec::new();
    for f in PRESENT.split_whitespace().filter(|f| !img.has(f)) {
        bad.push(format!("MISSING {f}"));
    }
    for f in EXECUTABLE.split_whitespace().filter(|f| !executable(&img.ask(&format!("stat {f}")))) {
        bad.push(format!("NOT EXECUTABLE {f}"));
    }
    // the device: its profile and every file of its overlay
    let id = format!("id = \"{}\"", c.device);
    if !img.ask("cat /usr/share/taunix/device.toml").lines().any(|l| l == id) {
        bad.push(format!("/usr/share/taunix/device.toml is not the profile of {}", c.device));
    }
    let overlay = c.devdir.join("overlay");
    let mut own = Vec::new();
    files(&overlay, &overlay, &mut own);
    for f in own.iter().filter(|f| !img.has(&format!("/{f}"))) {
        bad.push(format!("MISSING /{f} ({} overlay)", c.device));
    }
    // the second phase of an update runs while / is overwritten: nothing may come from there
    if img.dump("/usr/local/sbin/taunix-flash", &tmp).is_empty() || !is_static(&tmp).unwrap_or(false) {
        bad.push("taunix-flash is not static".into());
    }
    for f in GONE.split_whitespace().filter(|f| img.has(f)) {
        bad.push(format!("{f} must be gone"));
    }
    if !img.ask("ls /var/cache/apk").contains(".apk") {
        bad.push("package cache empty (first-boot apk fix needs it)".into());
    }
    for f in DEBUG_ONLY.split_whitespace() {
        match (c.debug, img.has(f)) {
            (true, false) => bad.push(format!("MISSING {f} (debug build)")),
            (false, true) => bad.push(format!("{f} must not be in a release build")),
            _ => {}
        }
    }
    if !c.debug && img.has("/etc/ssh/sshd_config.d") {
        bad.push("/etc/ssh/sshd_config.d must not be in a release build".into());
    }
    let console = img.ask("cat /etc/inittab").lines().any(|l| l.starts_with("ttyGS0:") && l.contains("--autologin root"));
    if console != c.debug {
        bad.push(format!("{} root login on ttyGS0 in a {kind} build", if console { "a" } else { "no" }));
    }
    let other = if c.debug { "release" } else { "debug" };
    for f in TYPED.split_whitespace() {
        let data = img.dump(f, &tmp);
        if !contains(&data, &format!("taunix-build-type={kind}")) || contains(&data, &format!("taunix-build-type={other}")) {
            bad.push(format!("{f} is not a {kind} build"));
        }
    }
    // system keys reach the shell; labwc's defaults (Alt-F4, amixer volume, …) stay out
    let rc = img.ask("cat /etc/xdg/labwc/rc.xml");
    if rc.contains("<default") {
        bad.push("/etc/xdg/labwc/rc.xml keeps labwc's default keybinds".into());
    }
    if !rc.contains("taunix-shell --key home") {
        bad.push("/etc/xdg/labwc/rc.xml does not bind the Home key".into());
    }
    if img.ask("cat /etc/taunix-build").trim().ends_with("-debug") != c.debug {
        bad.push(format!("/etc/taunix-build is not a {kind} build id"));
    }
    let _ = std::fs::remove_file(&tmp);
    for b in &bad {
        eprintln!("  {b}");
    }
    if !bad.is_empty() {
        return Err("image check failed".into());
    }
    eprintln!("  ok");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes() {
        let stat = |m: &str| format!("Inode: 12   Type: regular    Mode:  {m}   Flags: 0x80000");
        assert!(executable(&stat("0755")) && executable(&stat("0775")));
        assert!(!executable(&stat("0644")) && !executable(&stat("0700")) && !executable("File not found"));
    }
}
