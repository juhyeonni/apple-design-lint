use crate::profiles::Profile;
use crate::types::{RuleId, Severity};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::path::Path;

pub const CONFIG_FILE: &str = "apple-design-lint.config.json";

pub struct Config {
    pub profile: Profile,
    /// The chosen level of a rule; `None` turns it off.
    pub rules: HashMap<RuleId, Option<Severity>>,
}

impl Default for Config {
    fn default() -> Self {
        Config { profile: Profile::Touch, rules: HashMap::new() }
    }
}

/// Reads the config file, if there is one. A profile named on the command line wins over the file's.
pub fn load(cwd: &Path, config_path: Option<&str>, profile: Option<&str>) -> Result<Config, String> {
    let name = config_path.unwrap_or(CONFIG_FILE);
    let path = cwd.join(name);
    let mut config = if path.exists() {
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{name}: {e}"))?;
        parse(&text).map_err(|e| format!("{name}: {e}"))?
    } else if config_path.is_some() {
        return Err(format!("No such config file: {name}"));
    } else {
        Config::default()
    };
    if let Some(p) = profile {
        config.profile = profile_named(p)?;
    }
    Ok(config)
}

fn parse(text: &str) -> Result<Config, String> {
    let raw: Map<String, Value> = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let mut config = Config::default();
    for (key, value) in &raw {
        match key.as_str() {
            "profile" => config.profile = profile_named(value.as_str().unwrap_or(&value.to_string()))?,
            "rules" => {
                for (id, level) in value.as_object().ok_or("\"rules\" must be an object")? {
                    let rule = RuleId::from_id(id).ok_or_else(|| {
                        format!("Unknown rule \"{id}\"; the rules are {}", RuleId::ALL.map(RuleId::id).join(", "))
                    })?;
                    config.rules.insert(rule, level_named(id, level)?);
                }
            }
            _ => return Err(format!("Unknown key \"{key}\"")),
        }
    }
    Ok(config)
}

fn profile_named(name: &str) -> Result<Profile, String> {
    Profile::from_name(name).ok_or_else(|| format!("Unknown profile \"{name}\"; use touch or desktop"))
}

fn level_named(id: &str, level: &Value) -> Result<Option<Severity>, String> {
    match level.as_str() {
        Some("off") => Ok(None),
        Some("warning") => Ok(Some(Severity::Warning)),
        Some("error") => Ok(Some(Severity::Error)),
        _ => Err(format!("Unknown level {level} for {id}; use off, warning or error")),
    }
}
