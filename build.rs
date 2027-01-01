use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/orbit.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let icon_path = Path::new("assets/orbit.ico");
        if icon_path.exists() {
            let mut res = winres::WindowsResource::new();
            res.set_icon(icon_path.to_string_lossy().as_ref());
            res.set("ProductName", "TrackerX");
            res.set("FileDescription", "TrackerX - Desktop Productivity Suite");
            res.set("FileVersion", "1.0.0.0");
            res.set("ProductVersion", "1.0.0.0");
            res.compile().expect("Failed to embed Windows icon resource");
        }
    }
}
