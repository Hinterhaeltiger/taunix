//! `cargo taunus new`: write the template.
use crate::names;
use std::path::{Path, PathBuf};

/// Where the framework crates come from.
enum Sdk {
    Path(PathBuf),
    Git(String),
}

const DEFAULT_GIT: &str = "https://github.com/Hinterhaeltiger/taunix";

impl Sdk {
    /// The dependency's value; a git repository is searched for the crate by the dependency's name.
    fn dep(&self, dir: &str) -> String {
        match self {
            Sdk::Path(root) => format!("{{ path = \"{}\" }}", root.join(dir).display()),
            Sdk::Git(url) => format!("{{ git = \"{url}\" }}"),
        }
    }
}

pub fn run(args: &[String]) -> Result<(), String> {
    let (mut path, mut id, mut sdk) = (None, None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |what: &str| it.next().cloned().ok_or(format!("{what} needs a value"));
        match a.as_str() {
            "--id" => id = Some(value("--id")?),
            "--sdk-path" => sdk = Some(Sdk::Path(Path::new(&value("--sdk-path")?).canonicalize().map_err(|e| e.to_string())?)),
            "--sdk-git" => sdk = Some(Sdk::Git(value("--sdk-git")?)),
            p if !p.starts_with('-') && path.is_none() => path = Some(PathBuf::from(p)),
            other => return Err(format!("unexpected \"{other}\"")),
        }
    }
    let path = path.ok_or("which folder? cargo taunus new PATH")?;
    let name = path.file_name().and_then(|n| n.to_str()).ok_or("the folder needs a name")?.to_string();
    names::check_package(&name)?;
    if path.exists() {
        return Err(format!("{} exists already", path.display()));
    }
    let pascal = names::pascal(&name);
    let app_id = id.unwrap_or_else(|| format!("com.example.{pascal}"));
    let sdk = sdk.unwrap_or_else(|| Sdk::Git(DEFAULT_GIT.into()));
    let fill = |t: &str| {
        t.replace("{name}", &name)
            .replace("{pascal}", &pascal)
            .replace("{key}", &names::key(&name))
            .replace("{title}", &pascal)
            .replace("{app_id}", &app_id)
            .replace("{sdk_build}", &sdk.dep("libs/framework/app-build"))
            .replace("{sdk}", &sdk.dep("libs/framework/app"))
    };
    let files: [(&str, &str); 7] = [
        ("Cargo.toml", include_str!("../template/Cargo.toml")),
        ("build.rs", include_str!("../template/build.rs")),
        ("src/main.rs", include_str!("../template/main.rs")),
        ("ui/app.slint", include_str!("../template/app.slint")),
        ("lang/en.json", include_str!("../template/en.json")),
        ("lang/template.json", include_str!("../template/en.json")),
        (".gitignore", include_str!("../template/gitignore")),
    ];
    for (rel, text) in files {
        let to = path.join(rel);
        std::fs::create_dir_all(to.parent().unwrap()).map_err(|e| format!("{}: {e}", to.display()))?;
        std::fs::write(&to, fill(text)).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    println!("created {} (app ID {app_id}); try: cd {} && cargo taunus run", path.display(), path.display());
    Ok(())
}
