//! The names one app name gives: package, component, text keys, app ID.

/// `my-app` / `my_app` → `MyApp`.
pub fn pascal(name: &str) -> String {
    name.split(['-', '_'])
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut c = p.chars();
            c.next().map(|f| f.to_ascii_uppercase().to_string() + c.as_str()).unwrap_or_default()
        })
        .collect()
}

/// Cargo-style package name: letters, digits, `-` and `_`, starting with a letter.
pub fn check_package(name: &str) -> Result<(), String> {
    let ok = name.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if ok {
        Ok(())
    } else {
        Err(format!("\"{name}\" is not a package name: use letters, digits, - and _, starting with a letter"))
    }
}

/// Prefix of the app's text keys: `my-app` → `my-app` (the lowercase package name, dashes kept).
pub fn key(name: &str) -> String {
    name.to_ascii_lowercase().replace('_', "-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(pascal("my-app_two"), "MyAppTwo");
        assert_eq!(key("My_App"), "my-app");
        assert!(check_package("hello").is_ok());
        assert!(check_package("1app").is_err());
        assert!(check_package("a b").is_err());
    }
}
