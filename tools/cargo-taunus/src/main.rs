//! `cargo taunus new NAME` and `cargo taunus run`. See `cargo taunus help`.
mod names;
mod new;
mod run;

const HELP: &str = "cargo taunus: create and run Taunus apps

  cargo taunus new PATH [--lang rust|csharp|ruby] [--id com.example.Name]
                        [--sdk-path DIR | --sdk-git URL]
                  a new project in PATH (the folder name is the package name).
                  rust (default): a full GUI app on the framework.
                  csharp, ruby: a service-client program on the generated SDK (needs --sdk-path
                  to a checkout of taunix; GUI apps are Rust).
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
