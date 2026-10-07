use serde::Deserialize;
use std::{fs, path::PathBuf};
#[derive(Debug, Default, Deserialize)]
pub struct Config {
    pub interface: Option<String>,
}
impl Config {
    pub fn load() -> Result<Self, toml::de::Error> {
        let Some(path) = config_path() else {
            return Ok(Self::default());
        };
        match fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text),
            Err(_) => Ok(Self::default()),
        }
    }
}
fn config_path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config/packetglass/config.toml"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_interface() {
        assert_eq!(
            toml::from_str::<Config>("interface = 'eth0'")
                .unwrap()
                .interface
                .as_deref(),
            Some("eth0")
        );
    }
}
