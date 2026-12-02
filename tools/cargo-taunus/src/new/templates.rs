//! The files of each kind of project in each language, and how a plan fills their placeholders.
use super::{Kind, Lang, Plan, Sdk};
use crate::names;

/// (destination path (placeholders allowed), template text, executable?)
pub type File = (&'static str, &'static str, bool);

macro_rules! t {
    ($p:literal) => {
        include_str!(concat!("../../template/", $p))
    };
}

const APP_UI: &[File] = &[
    ("ui/app.slint", t!("app/app.slint"), false),
    ("lang/en.json", t!("app/en.json"), false),
    ("lang/template.json", t!("app/en.json"), false),
];

pub fn files(kind: Kind, lang: Lang) -> Vec<File> {
    let own: &[File] = match (kind, lang) {
        (Kind::App, Lang::Rust) => &[
            ("Cargo.toml", t!("app/rust/Cargo.toml"), false),
            ("build.rs", t!("app/rust/build.rs"), false),
            ("src/main.rs", t!("app/rust/main.rs"), false),
            (".gitignore", t!("app/rust/gitignore"), false),
        ],
        // the same window and texts as the Rust app; libtaunus_ui runs them
        (Kind::App, Lang::Ruby) => &[
            ("app.rb", t!("app/ruby/app.rb"), false),
            ("run.sh", t!("app/ruby/run.sh"), true),
            ("README.md", t!("app/ruby/README.md"), false),
            (".gitignore", t!("app/ruby/gitignore"), false),
        ],
        (Kind::App, Lang::CSharp) => &[],
        (Kind::Service, Lang::Rust) => &[
            ("Cargo.toml", t!("service/rust/Cargo.toml"), false),
            ("src/main.rs", t!("service/rust/main.rs"), false),
            (".gitignore", t!("service/rust/gitignore"), false),
        ],
        (Kind::Service, Lang::Ruby) => &[
            ("service.rb", t!("service/ruby/service.rb"), false),
            (".gitignore", t!("service/ruby/gitignore"), false),
        ],
        (Kind::Service, Lang::CSharp) => &[
            ("{pascal}.csproj", t!("service/csharp/csproj"), false),
            ("Program.cs", t!("service/csharp/Program.cs"), false),
            (".gitignore", t!("service/csharp/gitignore"), false),
        ],
        (Kind::Function, Lang::Rust) => &[
            ("Cargo.toml", t!("function/rust/Cargo.toml"), false),
            ("src/main.rs", t!("function/rust/main.rs"), false),
            (".gitignore", t!("function/rust/gitignore"), false),
        ],
        (Kind::Function, Lang::Ruby) => &[
            ("function.rb", t!("function/ruby/function.rb"), false),
            (".gitignore", t!("function/ruby/gitignore"), false),
        ],
        (Kind::Function, Lang::CSharp) => &[
            ("{pascal}.csproj", t!("function/csharp/csproj"), false),
            ("Program.cs", t!("function/csharp/Program.cs"), false),
            (".gitignore", t!("function/csharp/gitignore"), false),
        ],
    };
    let shared: &[File] = match kind {
        Kind::App => APP_UI,
        Kind::Service => &[("service.json", t!("service/service.json"), false), ("README.md", t!("service/README.md"), false)],
        Kind::Function => &[("function.json", t!("function/function.json"), false), ("README.md", t!("function/README.md"), false)],
    };
    own.iter().chain(shared).copied().collect()
}

/// A JSON string literal.
fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The program the supervisor (services) or Chat (functions) starts, relative to the project's folder.
fn exec(p: &Plan) -> Vec<String> {
    let script = if p.kind == Kind::Function { "function.rb" } else { "service.rb" };
    match p.lang {
        Lang::Rust => vec![format!("./{}", p.name)],
        Lang::Ruby => vec!["ruby".into(), script.into()],
        Lang::CSharp => vec![format!("./{}", names::pascal(&p.name))],
    }
}

/// How to try it on the PC.
fn run_pc(p: &Plan) -> &'static str {
    match (p.kind, p.lang) {
        (Kind::Function, Lang::Rust) => r#"echo '{"who": "Ada"}' | cargo run --release -q"#,
        (Kind::Function, Lang::Ruby) => r#"echo '{"who": "Ada"}' | ruby function.rb"#,
        (Kind::Function, Lang::CSharp) => r#"echo '{"who": "Ada"}' | dotnet run"#,
        (_, Lang::Rust) => "cargo run --release &",
        (_, Lang::Ruby) => "ruby service.rb &",
        (_, Lang::CSharp) => "dotnet run &",
    }
}

fn device_build(p: &Plan) -> &'static str {
    match p.lang {
        Lang::Rust => "Build it for the device (aarch64, musl: `cargo build --release --target aarch64-unknown-linux-musl`) and put the binary next to `service.json`.",
        Lang::Ruby => "Ruby is part of the system: the folder is all it needs.",
        Lang::CSharp => "Publish it for the device (`dotnet publish -r linux-musl-arm64`) and put the binary next to `service.json`.",
    }
}

pub fn fill(p: &Plan, text: &str) -> String {
    let pascal = names::pascal(&p.name);
    let (sdk_app, sdk_build, sdk_ruby_lib) = match &p.sdk {
        Some(Sdk::Path(root)) => (
            format!("{{ path = \"{}\" }}", root.join("libs/framework/app").display()),
            format!("{{ path = \"{}\" }}", root.join("libs/framework/app-build").display()),
            root.join("sdk/ruby/lib").display().to_string(),
        ),
        Some(Sdk::Git(url)) => (format!("{{ git = \"{url}\" }}"), format!("{{ git = \"{url}\" }}"), String::new()),
        None => Default::default(),
    };
    let exec = exec(p).iter().map(|s| json_str(s)).collect::<Vec<_>>().join(", ");
    text.replace("{name}", &p.name)
        .replace("{pascal}", &pascal)
        .replace("{key}", &names::key(&p.name))
        .replace("{title}", &p.title)
        .replace("{app_id}", &p.app_id)
        .replace("{sdk_build}", &sdk_build)
        .replace("{sdk}", &sdk_app)
        .replace("{sdk_ruby_lib}", &sdk_ruby_lib)
        .replace("{socket}", &p.socket)
        .replace("{fn_name}", &names::function_name(&p.name))
        .replace("{description_json}", &json_str(&p.description))
        .replace("{description}", &p.description)
        .replace("{exec_json}", &format!("[{exec}]"))
        .replace("{device_build}", device_build(p))
        .replace("{run_pc}", run_pc(p))
}

/// After creating: how to go on.
pub fn next_steps(p: &Plan) -> String {
    let dir = p.dir.display();
    match (p.kind, p.lang) {
        (Kind::App, Lang::Rust) => format!("cd {dir} && cargo taunus run"),
        (Kind::App, _) => format!("cd {dir} && ./run.sh"),
        _ => format!("cd {dir} && {}   (see README.md)", run_pc(p)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLACEHOLDERS: &[&str] = &[
        "{name}", "{pascal}", "{key}", "{title}", "{app_id}", "{sdk}", "{sdk_build}", "{sdk_ruby_lib}", "{socket}",
        "{fn_name}", "{description}", "{description_json}", "{exec_json}", "{device_build}", "{run_pc}",
    ];

    #[test]
    fn every_kind_and_language_fills_every_placeholder() {
        for kind in [Kind::App, Kind::Service, Kind::Function] {
            for &lang in kind.langs() {
                let p = Plan::example(kind, lang);
                let files = files(kind, lang);
                assert!(!files.is_empty());
                for (rel, text, _) in files {
                    for out in [fill(&p, rel), fill(&p, text)] {
                        for ph in PLACEHOLDERS {
                            assert!(!out.contains(ph), "{kind:?}/{lang:?} {rel}: {ph} left");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn manifests_are_json() {
        for (kind, file) in [(Kind::Service, "service.json"), (Kind::Function, "function.json")] {
            for &lang in kind.langs() {
                let mut p = Plan::example(kind, lang);
                p.description = "Says \"hi\"\\ back".into();
                let (_, text, _) = files(kind, lang).into_iter().find(|f| f.0 == file).unwrap();
                let v: serde_json::Value = serde_json::from_str(&fill(&p, text)).unwrap();
                assert_eq!(v["id"], "com.example.Weather");
                assert!(v["exec"].as_array().is_some_and(|a| !a.is_empty()));
                if kind == Kind::Function {
                    assert_eq!(v["description"], "Says \"hi\"\\ back");
                    assert_eq!(v["name"], "weather_now");
                }
            }
        }
    }
}
