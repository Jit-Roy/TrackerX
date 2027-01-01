<p align="center">
  <img src="docs/img/logo.png" alt="TrackerX Logo" width="160">
</p>

<p align="center">
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-2024-orange?logo=rust&logoColor=white" alt="Rust"></a>
  <a href="https://github.com/emilk/egui"><img src="https://img.shields.io/badge/GUI-egui%20%2F%20eframe-1f1f23?logo=rust&logoColor=white" alt="egui"></a>
  <a href="https://github.com/Jit-Roy/TrackerX/releases/tag/v1"><img src="https://img.shields.io/badge/Release-v1-D62839" alt="Release v1"></a>
  <a href="https://github.com/Jit-Roy/TrackerX/stargazers"><img src="https://img.shields.io/github/stars/Jit-Roy/TrackerX?style=flat&logo=github" alt="GitHub stars"></a>
</p>

TrackerX is a local-first, privacy-focused desktop productivity suite built with **Rust** and **egui (`eframe`)**. It provides a comprehensive set of tools to help you manage your daily tasks, habits, weekly plans, projects, notes, and personal journal in a clean, minimal desktop application.

## 📸 Screenshots

<p align="center">
  <img src="docs/img/1.png" width="48%">
  <img src="docs/img/2.png" width="48%">
  <img src="docs/img/3.png" width="48%">
  <img src="docs/img/4.png" width="48%">
</p>

## 🌟 Features

- **Recent Tasks & Time Tracker**: Organize active, overdue, and completed tasks with live session timers.
- **Habit Tracking**: Weekly check-in grid plus Month & Year progress calendars.
- **Weekly Planner**: Horizontal 7-day planning board with inline goals and daily notes.
- **Personal Diary**: Distraction-free journal with debounced auto-save and entry archive.
- **Notes Tree**: Infinite nested notebooks with full-text search, inline editing, and undoable delete.
- **Project Ideas**: Card grid for tracking project concepts and quick idea capture.
- **Local-First & Private**: All your data stays locally in SQLite with no cloud dependencies.

TrackerX stores its local application data in `%LOCALAPPDATA%\TrackerX` on Windows. The SQLite database is `trackerx.sqlite3`, and backups are stored in the `backups` subdirectory.

## 🛠️ Technology Stack

- **Language**: [Rust](https://www.rust-lang.org/) (Edition 2024)
- **GUI Framework**: [egui / eframe](https://github.com/emilk/egui)
- **Database**: [SQLite](https://www.sqlite.org/) via `rusqlite` (bundled)
- **Vector Icons**: [resvg](https://github.com/linebender/resvg)

## 🚀 Building & Running

1. **Clone the repository:**
   ```bash
   git clone https://github.com/Jit-Roy/TrackerX.git
   cd TrackerX
   ```

2. **Run in release mode:**
   ```bash
   cargo run --release
   ```

3. **Build standalone executable:**
   ```bash
   cargo build --release
   ```
   The compiled binary will be generated at `target/release/trackerx.exe`.

## 🤝 Contributing

Contributions, issues, and feature requests are welcome! Feel free to check the [issues page](https://github.com/Jit-Roy/TrackerX/issues).
