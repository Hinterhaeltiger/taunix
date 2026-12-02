//! `cargo taunus new NAME` and `cargo taunus run`. See `cargo taunus help`.
mod names;
mod new;
mod run;

const HELP: &str = "cargo taunus: create and run Taunus apps, services and AI functions

  cargo taunus new
                  asks what to make (GUI app, service, AI function), its name, app ID and
                  language, and creates it in ./NAME
  cargo taunus new PATH [--kind app|service|function] [--lang rust|ruby|csharp]
                        [--id com.example.Name] [--sdk-path DIR | --sdk-git URL]
                  the same without questions (the folder name is the package name).
                  GUI apps: Rust or Ruby (Ruby needs --sdk-path to a checkout of taunix);
                  services and AI functions: Rust, Ruby or C#
  cargo taunus run [--tv] [--lang CODE] [-- cargo run args]
                  build and run the Rust app in a window on this computer
  cargo taunus help";

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // cargo calls `cargo-taunus taunus <args>`
    if args.first().map(String::as_str) == Some("taunus") {
        args.remove(0);
    }
    let result = match args.first().map(String::as_str) {
        Some("new") => new::run(&args[1..]),
        Some("run") => run::run(&args[1..]),
        None | Some("help") | Some("--help") | Some("-h") => {
            println!("{HELP}");
            Ok(())
        }
        Some(other) => Err(format!("unknown command \"{other}\"\n\n{HELP}")),
    };
    if let Err(e) = result {
        eprintln!("cargo taunus: {e}");
        std::process::exit(1);
    }
}
