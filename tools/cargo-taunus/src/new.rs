//! `cargo taunus new`: write a starter project in the chosen language.
//! Rust is a full GUI app on the framework; C# and Ruby are service-client programs on the generated SDK.
use crate::names;
use std::path::{Path, PathBuf};

/// Where the framework crates and the SDK come from.
enum Sdk {
    Path(PathBuf),
    Git(String),
}

const DEFAULT_GIT: &str = "https://github.com/taunus-linux/taunix";

impl Sdk {
    /// A Cargo dependency's value; a git repository is searched for the crate by the dependency's name.
    fn dep(&self, dir: &str) -> String {
        match self {
            Sdk::Path(root) => format!("{{ path = \"{}\" }}", root.join(dir).display()),
            Sdk::Git(url) => format!("{{ git = \"{url}\" }}"),
        }
    }

    /// The checkout root, needed for C# and Ruby (their SDK is generated code, not a published package).
    fn root(&self, lang: Lang) -> Result<&Path, String> {
        match self {
            Sdk::Path(root) => Ok(root),
            Sdk::Git(_) => Err(format!(
                "{} apps need the SDK as files: pass --sdk-path DIR (a checkout of taunix)",
                lang.name()
            )),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Lang {
    Rust,
    CSharp,
    Ruby,
}

impl Lang {
    fn parse(s: &str) -> Result<Lang, String> {
        match s {
            "rust" | "rs" => Ok(Lang::Rust),
            "csharp" | "cs" | "c#" => Ok(Lang::CSharp),
            "ruby" | "rb" => Ok(Lang::Ruby),
            other => Err(format!("unknown language \"{other}\": rust, csharp or ruby")),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Lang::Rust => "Rust",
            Lang::CSharp => "C#",
            Lang::Ruby => "Ruby",
        }
    }

    /// The hint printed after creating, telling the developer how to run it.
    fn hint(self, dir: &str) -> String {
        match self {
            Lang::Rust => format!("cd {dir} && cargo taunus run"),
            Lang::CSharp => format!("cd {dir} && dotnet run   (with the services running)"),
            Lang::Ruby => format!("cd {dir} && ./run.sh   (with the services running)"),
        }
    }
}

/// (destination path, template bytes, executable?)
type File = (&'static str, &'static str, bool);

fn files(lang: Lang) -> &'static [File] {
    match lang {
        Lang::Rust => &[
            ("Cargo.toml", include_str!("../template/Cargo.toml"), false),
            ("build.rs", include_str!("../template/build.rs"), false),
            ("src/main.rs", include_str!("../template/main.rs"), false),
            ("ui/app.slint", include_str!("../template/app.slint"), false),
            ("lang/en.json", include_str!("../template/en.json"), false),
            ("lang/template.json", include_str!("../template/en.json"), false),
            (".gitignore", include_str!("../template/gitignore"), false),
        ],
        // the .csproj is named after the folder, so C# is written separately (see run)
        Lang::CSharp => &[
            ("Program.cs", include_str!("../template/csharp/Program.cs"), false),
            ("README.md", include_str!("../template/csharp/README.md"), false),
            (".gitignore", include_str!("../template/csharp/gitignore"), false),
        ],
        Lang::Ruby => &[
            ("app.rb", include_str!("../template/ruby/app.rb"), false),
            ("run.sh", include_str!("../template/ruby/run.sh"), true),
            ("README.md", include_str!("../template/ruby/README.md"), false),
            (".gitignore", include_str!("../template/ruby/gitignore"), false),
        ],
    }
}

pub fn run(args: &[String]) -> Result<(), String> {
    let (mut path, mut id, mut sdk, mut lang) = (None, None, None, Lang::Rust);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |what: &str| it.next().cloned().ok_or(format!("{what} needs a value"));
        match a.as_str() {
            "--id" => id = Some(value("--id")?),
            "--lang" => lang = Lang::parse(&value("--lang")?)?,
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

    // The SDK references the C# and Ruby templates need (absolute paths into the checkout).
    let (sdk_csproj, sdk_ruby_lib) = if lang == Lang::Rust {
        (String::new(), String::new())
    } else {
        let root = sdk.root(lang)?;
        (
            root.join("sdk/csharp/Taunus.Sdk.csproj").display().to_string(),
            root.join("sdk/ruby/lib").display().to_string(),
        )
    };

    let fill = |t: &str| {
        t.replace("{name}", &name)
            .replace("{pascal}", &pascal)
            .replace("{key}", &names::key(&name))
            .replace("{title}", &pascal)
            .replace("{app_id}", &app_id)
            .replace("{sdk_build}", &sdk.dep("libs/framework/app-build"))
            .replace("{sdk}", &sdk.dep("libs/framework/app"))
            .replace("{sdk_csproj}", &sdk_csproj)
            .replace("{sdk_ruby_lib}", &sdk_ruby_lib)
    };

    for (rel, text, exec) in files(lang) {
        write_file(&path, rel, &fill(text), *exec)?;
    }
    // the C# project file carries the folder name, so it is not in the static list
    if lang == Lang::CSharp {
        write_file(&path, &format!("{pascal}.csproj"), &fill(include_str!("../template/csharp/csproj")), false)?;
    }

    println!("created {} ({} app, app ID {app_id}); try: {}", path.display(), lang.name(), lang.hint(&path.display().to_string()));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_codes() {
        assert!(matches!(Lang::parse("rust"), Ok(Lang::Rust)));
        assert!(matches!(Lang::parse("cs"), Ok(Lang::CSharp)));
        assert!(matches!(Lang::parse("rb"), Ok(Lang::Ruby)));
        assert!(Lang::parse("python").is_err());
    }

    #[test]
    fn csharp_and_ruby_need_a_checkout() {
        // a git SDK has no files to reference; Rust never asks for root() (it uses dep())
        let git = Sdk::Git("x".into());
        assert!(git.root(Lang::CSharp).is_err());
        assert!(git.root(Lang::Ruby).is_err());
        assert!(matches!(Sdk::Path("/x".into()).root(Lang::CSharp), Ok(p) if p == Path::new("/x")));
    }
}

fn write_file(root: &Path, rel: &str, text: &str, exec: bool) -> Result<(), String> {
    let to = root.join(rel);
    std::fs::create_dir_all(to.parent().unwrap()).map_err(|e| format!("{}: {e}", to.display()))?;
    std::fs::write(&to, text).map_err(|e| format!("{}: {e}", to.display()))?;
    if exec {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&to, std::fs::Permissions::from_mode(0o755)).map_err(|e| format!("{}: {e}", to.display()))?;
        }
    }
    Ok(())
}
