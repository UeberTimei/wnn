use std::env;

use wnn_text::semicolon_items;

/// The `NNN_PLUG` table: `key:plugin` pairs separated by semicolons.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bindings {
    spec: String,
}

impl Bindings {
    pub fn from_env() -> Self {
        Self::parse(&env::var("NNN_PLUG").unwrap_or_default())
    }

    pub fn parse(spec: &str) -> Self {
        Self {
            spec: spec.to_string(),
        }
    }

    pub fn lookup(&self, key: char) -> Option<&str> {
        semicolon_items(&self.spec).find_map(|entry| {
            let plugin = entry.strip_prefix(key)?.strip_prefix(':')?;
            (!plugin.is_empty()).then_some(plugin)
        })
    }
}
