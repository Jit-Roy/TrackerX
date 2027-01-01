#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub mod app;
pub mod config;
pub mod core;
pub mod ui;

use std::path::PathBuf;

use config::AppPaths;
use ui::helper::win32_utils::set_app_user_model_id;

fn main() -> eframe::Result {
    set_app_user_model_id("trackerx.desktop.app.1");

    let mut args = std::env::args().skip(1);
    let mut capture_dir: Option<PathBuf> = None;
    let mut custom_appdata: Option<PathBuf> = None;

    while let Some(arg) = args.next() {
        if arg == "--capture-screenshots" {
            capture_dir = args.next().map(PathBuf::from);
        } else if arg == "--appdata" {
            custom_appdata = args.next().map(PathBuf::from);
        }
    }

    let app_paths = match custom_appdata {
        Some(dir) => AppPaths::from_base_dir(dir),
        None => AppPaths::new(),
    };

    app::TrackerXApp::run(app_paths, capture_dir)
}
