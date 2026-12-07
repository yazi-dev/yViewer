use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    #[serde(alias = "Port")]
    pub port: u16,
    #[serde(alias = "Token")]
    pub token: String,
    #[serde(alias = "WakeMac")]
    pub wake_mac: String,
    #[serde(alias = "WakeBroadcast")]
    pub wake_broadcast: String,
    #[serde(alias = "Language")]
    pub language: String,
    #[serde(alias = "OnboardingComplete")]
    pub onboarding_complete: bool,
    pub autostart: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port: 7443,
            token: new_token(),
            wake_mac: String::new(),
            wake_broadcast: "255.255.255.255".into(),
            language: "tr".into(),
            onboarding_complete: false,
            autostart: false,
        }
    }
}

pub fn new_token() -> String {
    let mut bytes = [0u8; 16];
    rand::rng().fill_bytes(&mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn data_dir() -> PathBuf {
    dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("yViewer")
}

pub fn transfer_dir() -> PathBuf { data_dir().join("Transfers") }

impl Config {
    pub fn path() -> PathBuf { data_dir().join("settings-rust.json") }

    pub fn load() -> Self {
        fs::read_to_string(Self::path()).ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_else(|| {
                let old = data_dir().join("settings.json");
                fs::read_to_string(old).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
            })
    }

    pub fn save(&self) -> std::io::Result<()> {
        fs::create_dir_all(data_dir())?;
        let path = Self::path();
        let temp = path.with_extension("tmp");
        fs::write(&temp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(temp, path)
    }
}
