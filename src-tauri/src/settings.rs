use crate::protocol::Mode;
use btleplug::api::BDAddr;
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub ble_address: String,
    pub audio_address: String,
    pub restore: bool,
    pub battery_alert: bool,
    pub preferred_mode: Mode,
}

impl Settings {
    pub fn validate(&self) -> Result<BDAddr, String> {
        let address = parse_address(&self.ble_address)?;
        if cfg!(target_os = "linux") || !self.audio_address.is_empty() {
            parse_address(&self.audio_address)?;
        }
        Ok(address)
    }
}

fn parse_address(address: &str) -> Result<BDAddr, String> {
    let valid = address.len() == 17
        && address
            .split(':')
            .all(|part| part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_hexdigit()));
    if valid {
        address
            .parse()
            .map_err(|_| "Endereço Bluetooth inválido.".into())
    } else {
        Err("Use seis pares hexadecimais separados por dois-pontos.".into())
    }
}

pub fn path() -> Result<PathBuf, String> {
    let (config, home) = if cfg!(windows) {
        ("APPDATA", "USERPROFILE")
    } else {
        ("XDG_CONFIG_HOME", "HOME")
    };
    env::var_os(config)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os(home).map(|home| PathBuf::from(home).join(".config")))
        .map(|dir| dir.join("qcy-h3").join("settings.json"))
        .ok_or_else(|| "Pasta de preferências indisponível.".into())
}

pub fn load(path: &Path) -> Result<Settings, String> {
    match fs::read(path) {
        Ok(data) => {
            let settings: Settings = serde_json::from_slice(&data)
                .map_err(|e| format!("Preferências inválidas: {e}"))?;
            settings.validate()?;
            Ok(settings)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
        Err(error) => Err(format!("Não foi possível ler preferências: {error}")),
    }
}

pub fn save(path: &Path, settings: &Settings) -> Result<(), String> {
    settings.validate()?;
    if path.exists() {
        load(path)?;
    }
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(parent)?;
        let mut file = tempfile::NamedTempFile::new_in(parent)?;
        serde_json::to_writer_pretty(file.as_file_mut(), settings)?;
        file.as_file().sync_all()?;
        file.persist(path)?;
        Ok(())
    })();
    result.map_err(|error| format!("Não foi possível salvar preferências: {error}"))
}
