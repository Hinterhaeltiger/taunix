//! `cargo taunus run`: the app in a window on this computer.
use std::process::Command;

pub fn run(args: &[String]) -> Result<(), String> {
    let mut cmd = Command::new("cargo");
    cmd.arg("run").arg("--release");
    let mut rest = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if rest {
            cmd.arg(a);
            continue;
        }
        match a.as_str() {
            "--tv" => {
                cmd.env("TAUNUS_FORM_FACTOR", "tv");
            }
            "--lang" => {
                cmd.env("TAUNUS_LANG", it.next().ok_or("--lang needs a language code")?);
            }
            "--" => rest = true,
            other => return Err(format!("unexpected \"{other}\"")),
        }
    }
    let status = cmd.status().map_err(|e| format!("cargo: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("cargo run failed ({status})"))
    }
}
