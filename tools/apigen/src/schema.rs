//! The description of a service (`api.toml`), see README.md.
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Api {
    /// Name of the service, PascalCase: `Clockd`.
    pub service: String,
    /// Socket file name in `$XDG_RUNTIME_DIR`.
    pub socket: String,
    #[serde(default)]
    pub doc: String,
    #[serde(default)]
    pub types: Vec<Message>,
    #[serde(default)]
    pub events: Vec<Message>,
    #[serde(default)]
    pub requests: Vec<Message>,
}

/// A struct (`types`), a message from the service (`events`) or one to it (`requests`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Message {
    pub name: String,
    #[serde(default)]
    pub doc: String,
    /// Requests: keys with a fixed text, `{ timer = "start" }`.
    #[serde(default, rename = "const")]
    pub constants: BTreeMap<String, String>,
    #[serde(default)]
    pub fields: Vec<Field>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    /// The key on the wire (snake_case).
    pub name: String,
    /// What a request's method calls the argument, when the key is no good name.
    pub param: Option<String>,
    #[serde(rename = "type")]
    pub ty: String,
    #[serde(default)]
    pub doc: String,
}

/// A parsed `type`: `u64`, `string`, `Alarm`, `[T]`, `[T; 7]`, `T?`.
#[derive(Debug, Clone, PartialEq)]
pub enum Ty {
    U32,
    U64,
    I64,
    Bool,
    Str,
    Named(String),
    List(Box<Ty>),
    Array(Box<Ty>, usize),
    Opt(Box<Ty>),
}

impl Ty {
    pub fn parse(s: &str) -> Result<Ty, String> {
        let s = s.trim();
        if let Some(inner) = s.strip_suffix('?') {
            return Ok(Ty::Opt(Box::new(Ty::parse(inner)?)));
        }
        if let Some(inner) = s.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
            return match inner.rsplit_once(';') {
                Some((t, n)) => Ok(Ty::Array(Box::new(Ty::parse(t)?), n.trim().parse().map_err(|_| format!("bad length in \"{s}\""))?)),
                None => Ok(Ty::List(Box::new(Ty::parse(inner)?))),
            };
        }
        Ok(match s {
            "u32" => Ty::U32,
            "u64" => Ty::U64,
            "i64" => Ty::I64,
            "bool" => Ty::Bool,
            "string" => Ty::Str,
            n if n.chars().next().is_some_and(|c| c.is_ascii_uppercase()) && n.chars().all(|c| c.is_ascii_alphanumeric()) => Ty::Named(n.into()),
            _ => return Err(format!("unknown type \"{s}\"")),
        })
    }
}

impl Api {
    pub fn parse(text: &str) -> Result<Api, String> {
        let api: Api = toml::from_str(text).map_err(|e| e.to_string())?;
        api.check()?;
        Ok(api)
    }

    fn check(&self) -> Result<(), String> {
        let names: Vec<&str> = self.types.iter().map(|t| t.name.as_str()).collect();
        let fields = self.types.iter().chain(&self.events).chain(&self.requests).flat_map(|m| m.fields.iter().map(move |f| (m, f)));
        for (m, f) in fields {
            let ty = Ty::parse(&f.ty).map_err(|e| format!("{}.{}: {e}", m.name, f.name))?;
            check_named(&ty, &names).map_err(|e| format!("{}.{}: {e}", m.name, f.name))?;
        }
        if self.events.is_empty() && self.requests.is_empty() {
            return Err("no events and no requests".into());
        }
        Ok(())
    }
}

fn check_named(ty: &Ty, names: &[&str]) -> Result<(), String> {
    match ty {
        Ty::Named(n) if !names.contains(&n.as_str()) => Err(format!("no type named {n}")),
        Ty::List(t) | Ty::Array(t, _) | Ty::Opt(t) => check_named(t, names),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn types() {
        assert_eq!(Ty::parse("[bool; 7]").unwrap(), Ty::Array(Box::new(Ty::Bool), 7));
        assert_eq!(Ty::parse("Timer?").unwrap(), Ty::Opt(Box::new(Ty::Named("Timer".into()))));
        assert_eq!(Ty::parse("[Alarm]").unwrap(), Ty::List(Box::new(Ty::Named("Alarm".into()))));
        assert!(Ty::parse("float").is_err());
    }

    #[test]
    fn clockd_is_valid() {
        Api::parse(include_str!("../../../session/clockd/api.toml")).unwrap();
    }

    #[test]
    fn unknown_type_name_is_caught() {
        let bad = "service = \"X\"\nsocket = \"x.sock\"\n[[events]]\nname = \"E\"\n[[events.fields]]\nname = \"a\"\ntype = \"Nope\"\n";
        assert!(Api::parse(bad).unwrap_err().contains("no type named Nope"));
    }
}
