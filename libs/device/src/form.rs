//! What kind of device this is, which decides how the UI looks and is driven.
use serde::Deserialize;

/// "tab": a touch screen held or close by. "tv": seen from afar, driven by a remote.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FormFactor {
    #[default]
    Tab,
    Tv,
}

impl FormFactor {
    pub fn parse(s: &str) -> Option<FormFactor> {
        match s {
            "tab" => Some(FormFactor::Tab),
            "tv" => Some(FormFactor::Tv),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            FormFactor::Tab => "tab",
            FormFactor::Tv => "tv",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_round_trips() {
        for f in [FormFactor::Tab, FormFactor::Tv] {
            assert_eq!(FormFactor::parse(f.as_str()), Some(f));
        }
        assert_eq!(FormFactor::parse("phone"), None);
    }
}
