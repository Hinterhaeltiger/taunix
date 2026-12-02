//! The Ruby binding (sdk/ruby/lib/taunus/ui.rb) against this build of the library: sdk/ruby/test/ui_smoke.rb, in
//! shot mode. Skipped without a `ruby` on the PATH.
use std::path::Path;
use std::process::Command;

#[test]
fn ruby_smoke() {
    if Command::new("ruby").arg("-v").output().is_err() {
        eprintln!("no ruby: skipped");
        return;
    }
    // target/<profile>/deps/ruby-<hash> -> target/<profile>/libtaunus_ui.so
    let exe = std::env::current_exe().unwrap();
    let lib = exe.parent().and_then(Path::parent).unwrap().join("libtaunus_ui.so");
    assert!(lib.is_file(), "{} is not built", lib.display());
    let sdk = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../sdk/ruby");
    let out = Command::new("ruby")
        .current_dir(&sdk)
        .args(["-Ilib", "test/ui_smoke.rb"])
        .env("TAUNUS_UI_LIB", &lib)
        .env("TAUNUS_SHOT", std::env::temp_dir().join("taunus-ui-ruby-smoke.png"))
        .env("TAUNUS_LANG", "en")
        .env_remove("TAUNUS_FORM_FACTOR")
        .output()
        .unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && text.contains("ui smoke: ok"), "{text}");
}
