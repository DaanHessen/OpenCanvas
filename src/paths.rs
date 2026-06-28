use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;

pub struct AppPaths {
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    pub database_file: PathBuf,
    pub config_file: PathBuf,
}

impl AppPaths {
    pub fn new() -> Self {
        let dirs = ProjectDirs::from("", "", "opencanvas").unwrap();
        let config_dir = dirs.config_dir().to_path_buf();
        let data_dir = dirs.data_local_dir().to_path_buf();
        
        Self {
            config_file: config_dir.join("config.toml"),
            database_file: data_dir.join("catalog.sqlite3"),
            config_dir,
            data_dir,
        }
    }

    pub fn ensure(&self) -> std::io::Result<()> {
        if !self.config_dir.exists() {
            fs::create_dir_all(&self.config_dir)?;
        }
        if !self.data_dir.exists() {
            fs::create_dir_all(&self.data_dir)?;
        }
        Ok(())
    }
}
