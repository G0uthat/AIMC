use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub struct StartupLog {
    file: File,
    path: PathBuf,
}

impl StartupLog {
    pub fn open_default() -> io::Result<Self> {
        let preferred = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|dir| dir.join("AIMC").join("logs"));
        if let Some(dir) = preferred {
            if let Ok(log) = Self::open(&dir) {
                return Ok(log);
            }
        }
        Self::open(&std::env::temp_dir().join("AIMC").join("logs"))
    }

    pub fn open(dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        let path = dir.join("startup.log");
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        Ok(Self { file, path })
    }

    pub fn record(&mut self, event: &str) -> io::Result<()> {
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or_default();
        let single_line = event.replace(['\r', '\n'], " ");
        writeln!(self.file, "{seconds} {single_line}")?;
        self.file.flush()
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_events_without_multiline_entries() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let mut log = StartupLog::open(dir.path())?;
        log.record("Inicio")?;
        log.record("Error\nprueba")?;
        let content = fs::read_to_string(log.path())?;
        assert_eq!(content.lines().count(), 2);
        assert!(content.contains("Error prueba"));
        Ok(())
    }
}
