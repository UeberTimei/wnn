use std::env;

/// The `NNN_PLUG` table: `key:plugin` pairs separated by semicolons.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bindings {
    pairs: Vec<(char, String)>,
}

impl Bindings {
    pub fn from_env() -> Self {
        env::var("NNN_PLUG")
            .map(|spec| Self::parse(&spec))
            .unwrap_or_default()
    }

    pub fn parse(spec: &str) -> Self {
        let pairs = spec.split(';').filter_map(pair).collect();
        Self { pairs }
    }

    pub fn lookup(&self, key: char) -> Option<&str> {
        self.pairs
            .iter()
            .find(|(candidate, _)| *candidate == key)
            .map(|(_, plugin)| plugin.as_str())
    }
}

fn pair(entry: &str) -> Option<(char, String)> {
    let mut symbols = entry.chars();
    let key = symbols.next()?;
    let plugin = symbols.as_str().strip_prefix(':')?;
    (!plugin.is_empty()).then(|| (key, plugin.to_string()))
}
