#![forbid(unsafe_code)]

pub mod diagnostics;

use aimc_core::{GalleryQuality, Preferences};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("No se encontró APPDATA")]
    NoAppData,
    #[error("Error de archivo: {0}")]
    Io(#[from] io::Error),
    #[error("Error al serializar: {0}")]
    Serialize(#[from] toml::ser::Error),
    #[error("Configuración no válida")]
    Invalid,
    #[error("Configuración de una versión más reciente ({0}); no se modificará")]
    FutureVersion(i64),
}

const CONFIG_VERSION: u32 = 4;

fn reject_future_version(bytes: &[u8]) -> Result<(), StorageError> {
    let version = std::str::from_utf8(bytes)
        .ok()
        .and_then(|text| toml::from_str::<toml::Value>(text).ok())
        .and_then(|value| value.get("version").and_then(toml::Value::as_integer));
    if let Some(version) = version {
        if version > i64::from(CONFIG_VERSION) {
            return Err(StorageError::FutureVersion(version));
        }
    }
    Ok(())
}

#[derive(Serialize, Deserialize)]
struct Config {
    version: u32,
    pointer_speed: f32,
    #[serde(default = "default_show_streak")]
    show_streak: bool,
    #[serde(default)]
    reduced_motion: bool,
    #[serde(default = "default_gallery_quality")]
    gallery_quality: String,
    #[serde(default = "default_prompt")]
    encouragement_prompt: String,
}

fn default_show_streak() -> bool {
    true
}
fn default_gallery_quality() -> String {
    GalleryQuality::default().key().into()
}

fn default_prompt() -> String {
    aimc_core::DEFAULT_PROMPT.into()
}

pub struct Loaded {
    pub preferences: Preferences,
    pub notice: Option<String>,
}

pub struct Storage {
    root: PathBuf,
}

impl Storage {
    pub fn windows() -> Result<Self, StorageError> {
        let root = std::env::var_os("APPDATA").ok_or(StorageError::NoAppData)?;
        Self::new(PathBuf::from(root).join("AIMC"))
    }

    pub fn new(root: PathBuf) -> Result<Self, StorageError> {
        fs::create_dir_all(&root)?;
        Ok(Self { root })
    }

    pub fn load(&self) -> Result<Loaded, StorageError> {
        let path = self.root.join("config.toml");
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(Loaded {
                    preferences: Preferences::default(),
                    notice: None,
                });
            }
            Err(error) => return Err(error.into()),
        };
        reject_future_version(&bytes)?;
        let decoded = std::str::from_utf8(&bytes)
            .ok()
            .and_then(|text| toml::from_str::<Config>(text).ok());
        if let Some(config) = decoded {
            let preferences = Preferences {
                pointer_speed: config.pointer_speed,
                show_streak: config.show_streak,
                reduced_motion: config.reduced_motion,
                gallery_quality: GalleryQuality::from_key(&config.gallery_quality)
                    .unwrap_or_default(),
                encouragement_prompt: config.encouragement_prompt,
            };
            if (1..=CONFIG_VERSION).contains(&config.version) && preferences.is_valid() {
                return Ok(Loaded {
                    preferences,
                    notice: None,
                });
            }
        }
        let backup_dir = self.root.join("backups");
        fs::create_dir_all(&backup_dir)?;
        let mut backup = tempfile::Builder::new()
            .prefix("config-")
            .suffix(".toml")
            .tempfile_in(backup_dir)?;
        backup.write_all(&bytes)?;
        backup.as_file().sync_all()?;
        let (_, backup_path) = backup.keep().map_err(|error| error.error)?;
        let preferences = Preferences::default();
        self.save(&preferences)?;
        Ok(Loaded {
            preferences,
            notice: Some(format!(
                "Configuración restaurada. Respaldo: {}",
                backup_path.display()
            )),
        })
    }

    pub fn save(&self, preferences: &Preferences) -> Result<(), StorageError> {
        if !preferences.is_valid() {
            return Err(StorageError::Invalid);
        }
        match fs::read(self.root.join("config.toml")) {
            Ok(bytes) => reject_future_version(&bytes)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        let config = Config {
            version: CONFIG_VERSION,
            pointer_speed: preferences.pointer_speed,
            show_streak: preferences.show_streak,
            reduced_motion: preferences.reduced_motion,
            gallery_quality: preferences.gallery_quality.key().into(),
            encouragement_prompt: preferences.encouragement_prompt.clone(),
        };
        let data = toml::to_string_pretty(&config)?;
        let mut file = tempfile::NamedTempFile::new_in(&self.root)?;
        file.write_all(data.as_bytes())?;
        file.as_file().sync_all()?;
        file.persist(self.root.join("config.toml"))
            .map_err(|error| error.error)?;
        Ok(())
    }

    pub fn root(&self) -> &Path {
        &self.root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() -> Result<(), StorageError> {
        let dir = tempfile::tempdir()?;
        let storage = Storage::new(dir.path().to_path_buf())?;
        let preferences = Preferences {
            pointer_speed: 1.25,
            show_streak: false,
            reduced_motion: true,
            gallery_quality: GalleryQuality::Low,
            encouragement_prompt: "Un mensaje breve".into(),
        };
        storage.save(&preferences)?;
        assert_eq!(storage.load()?.preferences, preferences);
        Ok(())
    }

    #[test]
    fn version_one_loads_with_new_defaults() -> Result<(), StorageError> {
        let dir = tempfile::tempdir()?;
        let storage = Storage::new(dir.path().to_path_buf())?;
        fs::write(
            storage.root().join("config.toml"),
            "version = 1\npointer_speed = 1.25\n",
        )?;
        let loaded = storage.load()?;
        assert_eq!(
            loaded.preferences,
            Preferences {
                pointer_speed: 1.25,
                ..Preferences::default()
            }
        );
        assert!(loaded.notice.is_none());
        Ok(())
    }

    #[test]
    fn version_two_loads_with_motion_default() -> Result<(), StorageError> {
        let dir = tempfile::tempdir()?;
        let storage = Storage::new(dir.path().to_path_buf())?;
        fs::write(
            storage.root().join("config.toml"),
            "version = 2\npointer_speed = 1.25\nshow_streak = false\n",
        )?;
        let loaded = storage.load()?;
        assert!(!loaded.preferences.reduced_motion);
        assert!(!loaded.preferences.show_streak);
        assert!(loaded.notice.is_none());
        Ok(())
    }

    #[test]
    fn version_three_preserves_motion_and_defaults_quality() -> Result<(), StorageError> {
        let dir = tempfile::tempdir()?;
        let storage = Storage::new(dir.path().to_path_buf())?;
        fs::write(
            storage.root().join("config.toml"),
            "version = 3\npointer_speed = 1.0\nreduced_motion = true\n",
        )?;
        let loaded = storage.load()?;
        assert!(loaded.preferences.reduced_motion);
        assert_eq!(loaded.preferences.gallery_quality, GalleryQuality::Medium);
        assert!(loaded.notice.is_none());
        Ok(())
    }

    #[test]
    fn unknown_quality_uses_safe_default() -> Result<(), StorageError> {
        let dir = tempfile::tempdir()?;
        let storage = Storage::new(dir.path().to_path_buf())?;
        fs::write(
            storage.root().join("config.toml"),
            "version = 4\npointer_speed = 1.0\ngallery_quality = \"unknown\"\n",
        )?;
        let loaded = storage.load()?;
        assert_eq!(loaded.preferences.gallery_quality, GalleryQuality::Medium);
        assert!(loaded.notice.is_none());
        Ok(())
    }

    #[test]
    fn future_config_is_preserved() -> Result<(), StorageError> {
        let dir = tempfile::tempdir()?;
        let storage = Storage::new(dir.path().to_path_buf())?;
        let path = storage.root().join("config.toml");
        let original = "version = 99\nnew_setting = true\n";
        fs::write(&path, original)?;
        assert!(matches!(
            storage.load(),
            Err(StorageError::FutureVersion(99))
        ));
        assert!(matches!(
            storage.save(&Preferences::default()),
            Err(StorageError::FutureVersion(99))
        ));
        assert_eq!(fs::read_to_string(&path)?, original);
        assert!(!storage.root().join("backups").exists());
        Ok(())
    }

    #[test]
    fn broken_config_is_backed_up() -> Result<(), StorageError> {
        let dir = tempfile::tempdir()?;
        let storage = Storage::new(dir.path().to_path_buf())?;
        fs::write(storage.root().join("config.toml"), "bad = [")?;
        let loaded = storage.load()?;
        assert_eq!(loaded.preferences, Preferences::default());
        assert!(loaded.notice.is_some());
        assert_eq!(fs::read_dir(storage.root().join("backups"))?.count(), 1);
        Ok(())
    }
}
