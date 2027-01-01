use std::env;
use std::fs;
use std::path::PathBuf;

pub fn app_data_dir() -> PathBuf {
    let base = if let Some(local_app_data) = env::var_os("LOCALAPPDATA") {
        PathBuf::from(local_app_data).join("TrackerX")
    } else if let Some(home) = env::var_os("USERPROFILE").or_else(|| env::var_os("HOME")) {
        PathBuf::from(home).join(".trackerx")
    } else {
        PathBuf::from(".trackerx")
    };
    let _ = fs::create_dir_all(&base);
    base
}

#[derive(Clone, Debug)]
pub struct AppPaths {
    pub base_dir: PathBuf,
}

impl AppPaths {
    pub fn new() -> Self {
        Self {
            base_dir: app_data_dir(),
        }
    }

    pub fn from_base_dir(base_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&base_dir);
        Self { base_dir }
    }

    pub fn database_path(&self) -> PathBuf {
        self.base_dir.join("trackerx.sqlite3")
    }

    pub fn backup_dir(&self) -> PathBuf {
        let path = self.base_dir.join("backups");
        let _ = fs::create_dir_all(&path);
        path
    }
}

impl Default for AppPaths {
    fn default() -> Self {
        Self::new()
    }
}
