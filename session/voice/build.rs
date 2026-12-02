// On the device target, compile csrc/stt.c and link libwhisper from the sysroot (see ../../.cargo/config.toml);
// host builds (tests of the wake word and the endpointing) go without speech recognition.
fn main() {
    taunus_i18n::generate::rust();
    println!("cargo:rerun-if-changed=csrc");
    println!("cargo::rustc-check-cfg=cfg(stt)");
    let target = std::env::var("TARGET").unwrap_or_default();
    if !target.starts_with("aarch64") {
        return;
    }
    let sysroot = concat!(env!("CARGO_MANIFEST_DIR"), "/../../work/sysroot-aarch64");
    cc::Build::new()
        .compiler("clang")
        .flag("--target=aarch64-alpine-linux-musl")
        .flag(format!("--sysroot={sysroot}"))
        .include("csrc")
        .file("csrc/stt.c")
        .compile("taunus_stt");
    println!("cargo:rustc-link-search=native={sysroot}/usr/lib/whisper.cpp");
    println!("cargo:rustc-link-lib=dylib=whisper");
    println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/whisper.cpp");
    println!("cargo:rustc-link-arg=-Wl,-rpath-link,{sysroot}/usr/lib");
    // ggml_backend_load_all_from_path
    println!("cargo:rustc-link-search=native={sysroot}/usr/lib");
    println!("cargo:rustc-link-arg={sysroot}/usr/lib/libggml.so.0");
    println!("cargo:rustc-cfg=stt");
}
