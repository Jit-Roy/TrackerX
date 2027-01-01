use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::{Datelike, Duration, Local};
use eframe::egui::{self, ColorImage};
use tray_icon::{Icon as TrayIconImage, TrayIcon, TrayIconBuilder};

use crate::config::AppPaths;
use crate::core::database::Database;
use crate::core::models::{
    DiaryEntry, Habit, NoteNode, Project, ProjectIdea, Task, TaskStatus, WeeklyGoalEntry,
};
use crate::core::services::ProductivityService;
use crate::core::theme::{apply_theme, install_fonts};
use crate::ui::habit_progress::ProgressMode;
use crate::ui::helper::icons::{build_orbit_icon, render_logo_rgba};
use crate::ui::main_window::MainWindow;

pub struct TrackerXApp {
    pub service: ProductivityService,
    pub window: MainWindow,
    pub tray: Option<TrayIcon>,
    theme_mode: String,
    capture: Option<CaptureRunner>,
}

struct CaptureRunner {
    out_dir: PathBuf,
    step: usize,
    wait_frames: u8,
    in_flight: bool,
    pending_save: Arc<Mutex<Option<(String, Arc<ColorImage>)>>>,
}

impl CaptureRunner {
    fn new(out_dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&out_dir);
        Self {
            out_dir,
            step: 0,
            wait_frames: 4,
            in_flight: false,
            pending_save: Arc::new(Mutex::new(None)),
        }
    }
}

impl TrackerXApp {
    pub fn run(app_paths: AppPaths, capture_dir: Option<PathBuf>) -> eframe::Result {
        let database = Database::new(app_paths.database_path())
            .expect("Failed to open TrackerX database");
        let service = ProductivityService::new(database);
        let theme_mode = service.get_setting("theme", "dark");
        service.set_setting("theme", &theme_mode);

        if capture_dir.is_some() {
            seed_demo_data(&service);
        }

        let icon = Arc::new(build_orbit_icon(256));
        let mut native_options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_title("TrackerX")
                .with_decorations(false)
                .with_inner_size([1520.0, 960.0])
                .with_min_inner_size([880.0, 600.0])
                .with_icon(icon),
            ..Default::default()
        };

        if capture_dir.is_some() {
            // Do not overwrite user's normal persistence state during automated capture
            native_options.persist_window = false;
        }

        let capture_flag = capture_dir.clone();
        eframe::run_native(
            "TrackerX",
            native_options,
            Box::new(move |cc| {
                install_fonts(&cc.egui_ctx);
                apply_theme(&cc.egui_ctx, &theme_mode);

                let tray = if capture_flag.is_none() {
                    build_tray_icon()
                } else {
                    None
                };

                let window = MainWindow::new(service.clone());
                let capture = capture_flag.map(CaptureRunner::new);

                Ok(Box::new(TrackerXApp {
                    service,
                    window,
                    tray,
                    theme_mode,
                    capture,
                }))
            }),
        )
    }

    pub fn apply_theme(&mut self, ctx: &egui::Context, mode: &str) {
        self.theme_mode = mode.to_string();
        self.service.set_setting("theme", mode);
        apply_theme(ctx, mode);
    }

    fn drive_capture(&mut self, ctx: &egui::Context) {
        let Some(cap) = self.capture.as_mut() else {
            return;
        };

        // Flush any completed screenshot image first
        let finished = {
            let mut guard = cap.pending_save.lock().unwrap();
            guard.take()
        };
        if let Some((filename, img)) = finished {
            let path = cap.out_dir.join(filename);
            if let Err(e) = save_color_image_png(&path, &img) {
                eprintln!("Failed writing screenshot {}: {e}", path.display());
            }
            cap.in_flight = false;
            cap.step += 1;
            cap.wait_frames = 3;
            ctx.request_repaint();
            return;
        }

        if cap.in_flight {
            ctx.request_repaint();
            return;
        }

        if cap.wait_frames > 0 {
            if cap.wait_frames == 3 {
                apply_capture_step(cap.step, &mut self.window, ctx);
            }
            cap.wait_frames -= 1;
            ctx.request_repaint();
            return;
        }

        let Some(filename) = capture_step_filename(cap.step) else {
            // Finished all captures — close cleanly
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };

        cap.in_flight = true;
        let slot = Arc::clone(&cap.pending_save);
        let name_owned = filename.to_string();
        let ctx_clone = ctx.clone();
        ctx.request_screenshot(move |img| {
            *slot.lock().unwrap() = Some((name_owned, img));
            ctx_clone.request_repaint();
        });
        ctx.request_repaint();
    }
}

impl eframe::App for TrackerXApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.viewport().close_requested()) {
            self.window.diary.flush_pending_save();
            self.window.notes.flush_pending();
        }
        self.window.show(ui, frame);
        self.drive_capture(&ctx);
    }
}

fn build_tray_icon() -> Option<TrayIcon> {
    let rgba = render_logo_rgba(16);
    let icon = TrayIconImage::from_rgba(rgba, 16, 16).ok()?;
    TrayIconBuilder::new()
        .with_tooltip("TrackerX")
        .with_icon(icon)
        .build()
        .ok()
}

fn capture_step_filename(step: usize) -> Option<&'static str> {
    match step {
        0 => Some("01_recent_full.png"),
        1 => Some("01c_recent_drawer_new.png"),
        2 => Some("01d_recent_drawer_edit.png"),
        3 => Some("01f_sidebar_collapsed.png"),
        4 => Some("02_habits_full.png"),
        5 => Some("02c_habits_drawer_new.png"),
        6 => Some("02d_habits_drawer_edit_month.png"),
        7 => Some("02e_habits_drawer_edit_year.png"),
        8 => Some("03_planner_full.png"),
        9 => Some("03b_planner_inline_add.png"),
        10 => Some("04_diary_entry_loaded.png"),
        11 => Some("04b_diary_sidebar_collapsed.png"),
        12 => Some("05_notes_full.png"),
        13 => Some("05d_notes_toast_undo.png"),
        14 => Some("05e_notes_collapsed.png"),
        15 => Some("06_projects_full.png"),
        16 => Some("06c_projects_drawer_new.png"),
        17 => Some("06d_projects_drawer_edit.png"),
        _ => None,
    }
}

fn apply_capture_step(step: usize, w: &mut MainWindow, ctx: &egui::Context) {
    match step {
        0 => {
            w.sidebar.snap_collapsed(false);
            w.set_current_tab(0);
            w.today.drawer.snap_closed();
        }
        1 => {
            w.set_current_tab(0);
            w.today.add_task(ctx);
            w.today.drawer.snap_open();
        }
        2 => {
            w.set_current_tab(0);
            if let Some(tid) = w.service.tasks.list().first().and_then(|t| t.id) {
                w.today.edit_task(ctx, tid);
                w.today.drawer.snap_open();
            }
        }
        3 => {
            w.today.drawer.snap_closed();
            w.set_current_tab(0);
            w.sidebar.snap_collapsed(true);
        }
        4 => {
            w.sidebar.snap_collapsed(false);
            w.set_current_tab(1);
            w.habits.drawer.snap_closed();
        }
        5 => {
            w.set_current_tab(1);
            w.habits.add_habit(ctx);
            w.habits.drawer.snap_open();
        }
        6 => {
            w.set_current_tab(1);
            if let Some(hid) = w.service.habits.list().first().and_then(|h| h.id) {
                w.habits.edit_habit(ctx, hid);
                if let Some(form) = w.habits.form.as_mut()
                    && let Some(prog) = form.progress.as_mut()
                {
                    prog.mode = ProgressMode::Month;
                }
                w.habits.drawer.snap_open();
            }
        }
        7 => {
            if let Some(form) = w.habits.form.as_mut()
                && let Some(prog) = form.progress.as_mut()
            {
                prog.mode = ProgressMode::Year;
            }
        }
        8 => {
            w.habits.drawer.snap_closed();
            w.set_current_tab(2);
            w.planner.active_inline_day = None;
        }
        9 => {
            w.set_current_tab(2);
            let today_dow = Local::now().weekday().num_days_from_monday() as usize;
            w.planner.active_inline_day = Some(today_dow);
            w.planner.inline_text = "Finalize release checklist".to_string();
        }
        10 => {
            w.planner.active_inline_day = None;
            w.set_current_tab(3);
            w.diary.set_sidebar_visible(true);
        }
        11 => {
            w.set_current_tab(3);
            w.diary.set_sidebar_visible(false);
        }
        12 => {
            w.diary.set_sidebar_visible(true);
            w.set_current_tab(4);
            w.notes.set_sidebar_visible(true);
            // Expand roots & select leaf
            let roots = w.service.get_root_nodes();
            if let Some(r0) = roots.first()
                && let Some(r0_id) = r0.id
            {
                w.notes.expanded.insert(r0_id);
                let children = w.service.get_node_children(r0_id);
                if let Some(c0) = children.first()
                    && let Some(c0_id) = c0.id
                {
                    w.notes.expanded.insert(c0_id);
                    let grand = w.service.get_node_children(c0_id);
                    if let Some(g0) = grand.first()
                        && let Some(g0_id) = g0.id
                    {
                        w.notes.select_node(Some(g0_id));
                    } else {
                        w.notes.select_node(Some(c0_id));
                    }
                }
            }
        }
        13 => {
            w.set_current_tab(4);
            let roots = w.service.get_root_nodes();
            if let Some(last) = roots.last()
                && let Some(nid) = last.id
            {
                let now = ctx.input(|i| i.time);
                w.notes.request_delete(nid, now);
            }
        }
        14 => {
            w.notes.flush_pending();
            w.set_current_tab(4);
            w.notes.set_sidebar_visible(false);
        }
        15 => {
            w.notes.set_sidebar_visible(true);
            w.set_current_tab(5);
            w.projects.drawer.snap_closed();
        }
        16 => {
            w.set_current_tab(5);
            w.projects.add_project(ctx);
            w.projects.drawer.snap_open();
        }
        17 => {
            w.set_current_tab(5);
            if let Some(pid) = w.service.list_projects().first().and_then(|p| p.id) {
                w.projects.edit_project(pid, ctx);
                w.projects.drawer.snap_open();
            }
        }
        _ => {}
    }
}

fn seed_demo_data(service: &ProductivityService) {
    let today = Local::now().date_naive();

    if service.tasks.list().is_empty() {
        let t1 = Task {
            title: "Review Q1 roadmap & milestones".into(),
            description: "Align engineering sprint deliverables with product timeline.".into(),
            due_date: Some(today),
            total_tracked_seconds: 1545,
            ..Default::default()
        };
        service.create_task(&t1);

        let t2 = Task {
            title: "Ship Rust egui UI parity rewrite".into(),
            description: "Match every pixel, margin, font, and hover state.".into(),
            due_date: Some(today),
            ..Default::default()
        };
        service.create_task(&t2);

        let t3 = Task {
            title: "Prepare architecture review slides".into(),
            due_date: Some(today + Duration::days(1)),
            ..Default::default()
        };
        service.create_task(&t3);

        let t4 = Task {
            title: "Renew workstation domain certificate".into(),
            due_date: Some(today - Duration::days(3)),
            ..Default::default()
        };
        service.create_task(&t4);

        let t5 = Task {
            title: "Migrate database schema to SQLite WAL".into(),
            due_date: Some(today),
            status: TaskStatus::Completed,
            ..Default::default()
        };
        service.create_task(&t5);
    }

    if service.habits.list().is_empty() {
        let h1_id = service.create_habit(&Habit {
            id: None,
            title: "Morning Deep Work".into(),
            description: "90 min uninterrupted coding before noon".into(),
            created_date: Some(today - Duration::days(60)),
        });
        for offset in [0, 1, 2, 3, 5, 6, 8, 10, 12, 15, 19, 22, 27] {
            service
                .habits
                .mark_completed(h1_id, Some(today - Duration::days(offset)));
        }

        let h2_id = service.create_habit(&Habit {
            id: None,
            title: "Strength Training".into(),
            description: "45 min compound lifts & mobility".into(),
            created_date: Some(today - Duration::days(45)),
        });
        for offset in [0, 2, 4, 7, 9, 11, 14] {
            service
                .habits
                .mark_completed(h2_id, Some(today - Duration::days(offset)));
        }

        let h3_id = service.create_habit(&Habit {
            id: None,
            title: "Read 20 Pages".into(),
            description: "Systems engineering & design literature".into(),
            created_date: Some(today - Duration::days(30)),
        });
        for offset in [0, 1, 5, 6] {
            service
                .habits
                .mark_completed(h3_id, Some(today - Duration::days(offset)));
        }
    }

    let monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);
    let plan = service.get_or_create_weekly_plan(monday);
    if plan.entries.is_empty()
        && let Some(pid) = plan.id
    {
        let today_dow = today.weekday().num_days_from_monday() as i32;
        service.create_weekly_goal_entry(
            pid,
            &WeeklyGoalEntry {
                id: None,
                planner_id: Some(pid),
                title: "Complete UI screenshot verification".into(),
                day_of_week: today_dow,
                completed: false,
            },
        );
        service.create_weekly_goal_entry(
            pid,
            &WeeklyGoalEntry {
                id: None,
                planner_id: Some(pid),
                title: "Refactor repository queries".into(),
                day_of_week: today_dow,
                completed: true,
            },
        );
        service.create_weekly_goal_entry(
            pid,
            &WeeklyGoalEntry {
                id: None,
                planner_id: Some(pid),
                title: "Weekly sprint planning".into(),
                day_of_week: 0,
                completed: true,
            },
        );
        service.create_weekly_goal_entry(
            pid,
            &WeeklyGoalEntry {
                id: None,
                planner_id: Some(pid),
                title: "Architecture review sync".into(),
                day_of_week: 2,
                completed: false,
            },
        );
        service.save_weekly_plan_note(
            pid,
            today_dow,
            "Prioritize 1:1 visual parity across dark surfaces and typography.",
        );
    }

    if service.list_diary_entries().is_empty() {
        service.create_diary_entry(&DiaryEntry {
            id: None,
            entry_date: today,
            content: "Started the day refining typography spacing and smooth drawer animations. Keeping the interface strict monochrome keeps focus entirely on the work.\n\nSmall wins compound cleanly when tracked consistently.".into(),
        });
        service.create_diary_entry(&DiaryEntry {
            id: None,
            entry_date: today - Duration::days(1),
            content: "Wrapped up database layer parity and SQLite migrations. Zero regressions in schema compatibility.".into(),
        });
        service.create_diary_entry(&DiaryEntry {
            id: None,
            entry_date: today - Duration::days(4),
            content: "Sketched out the week-ring application icon and refined taskbar DPI scaling on Windows.".into(),
        });
    }

    if service.get_root_nodes().is_empty() {
        let arch_id = service.create_node(&NoteNode {
            id: None,
            parent_id: None,
            title: "Architecture".into(),
            content: "Top-level system overview and design notes.".into(),
            sort_order: 0,
            updated_at: String::new(),
        });
        let render_id = service.create_node(&NoteNode {
            id: None,
            parent_id: Some(arch_id),
            title: "Rendering Pipeline".into(),
            content: "Immediate-mode vector geometry and SVG icon rasterization.".into(),
            sort_order: 0,
            updated_at: String::new(),
        });
        service.create_node(&NoteNode {
            id: None,
            parent_id: Some(render_id),
            title: "Custom Bezier Connectors".into(),
            content: "Tree connector paths use cubic Bezier rounding with radius 8px and active ancestor path highlighting in #e8e8ed.\n\nAll panels maintain strict #111111 / #0a0a0a layered elevation.".into(),
            sort_order: 0,
            updated_at: String::new(),
        });
        service.create_node(&NoteNode {
            id: None,
            parent_id: Some(arch_id),
            title: "State & Persistence".into(),
            content: "SQLite bundled backend with WAL pragmas.".into(),
            sort_order: 1,
            updated_at: String::new(),
        });
        service.create_node(&NoteNode {
            id: None,
            parent_id: None,
            title: "Reading List".into(),
            content: "Papers and references on procedural UI layout.".into(),
            sort_order: 1,
            updated_at: String::new(),
        });
    }

    if service.list_projects().is_empty() {
        let projects = [
            (
                "TrackerX",
                "Minimalist desktop productivity suite.",
                vec!["Native egui rewrite", "Deterministic UI parity tests", "Custom Win32 DWM bar"],
            ),
            (
                "Nebula Sync",
                "Local-first encrypted file synchronization daemon.",
                vec!["Content-defined chunking", "Zero-knowledge delta log"],
            ),
            (
                "Zero-Latency Audio",
                "Real-time WASAPI spatial DSP engine.",
                vec!["Lock-free ring buffer", "SIMD biquad filters"],
            ),
            (
                "Shader Playground",
                "Live WGSL compute & raymarching sandbox.",
                vec!["Hot-reload uniform inspector"],
            ),
            (
                "CLI Telemetry",
                "Lightweight terminal sparkline profiler.",
                vec!["Sub-millisecond ring aggregator", "ANSI canvas renderer"],
            ),
            (
                "Personal Wiki",
                "Backlinked markdown knowledge graph.",
                vec![],
            ),
        ];
        for (title, desc, ideas) in projects {
            let pid = service.create_project(&Project {
                id: None,
                title: title.into(),
                description: desc.into(),
                ideas: Vec::new(),
            });
            for idea in ideas {
                service.add_project_idea(
                    pid,
                    &ProjectIdea {
                        id: None,
                        project_id: Some(pid),
                        title: idea.into(),
                    },
                );
            }
        }
    }
}

/// Minimal zero-dependency uncompressed-DEFLATE RGBA8 PNG writer.
fn save_color_image_png(path: &Path, img: &ColorImage) -> std::io::Result<()> {
    let w = img.width() as u32;
    let h = img.height() as u32;
    let row_bytes = (w as usize) * 4;
    let pixels = img.pixels();
    let mut raw = Vec::with_capacity((row_bytes + 1) * (h as usize));
    for y in 0..(h as usize) {
        raw.push(0u8); // filter type 0 (None)
        for x in 0..(w as usize) {
            let rgba = pixels[y * (w as usize) + x].to_srgba_unmultiplied();
            raw.extend_from_slice(&rgba);
        }
    }

    // Wrap raw scanlines in zlib stored DEFLATE stream
    let mut zlib = Vec::with_capacity(raw.len() + 64);
    zlib.extend_from_slice(&[0x78, 0x01]); // zlib CMF/FLG (no compression / fast)
    let mut offset = 0usize;
    while offset < raw.len() {
        let chunk_len = (raw.len() - offset).min(65535);
        let is_last = offset + chunk_len == raw.len();
        zlib.push(if is_last { 0x01 } else { 0x00 });
        let len16 = chunk_len as u16;
        let nlen16 = !len16;
        zlib.extend_from_slice(&len16.to_le_bytes());
        zlib.extend_from_slice(&nlen16.to_le_bytes());
        zlib.extend_from_slice(&raw[offset..offset + chunk_len]);
        offset += chunk_len;
    }
    let adler = adler32(&raw);
    zlib.extend_from_slice(&adler.to_be_bytes());

    let mut png = Vec::with_capacity(zlib.len() + 128);
    png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    write_png_chunk(&mut png, b"IHDR", &ihdr);
    write_png_chunk(&mut png, b"IDAT", &zlib);
    write_png_chunk(&mut png, b"IEND", &[]);

    std::fs::write(path, png)
}

fn write_png_chunk(out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(data);
    let mut crc_buf = Vec::with_capacity(4 + data.len());
    crc_buf.extend_from_slice(tag);
    crc_buf.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_buf).to_be_bytes());
}

fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65521;
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + byte as u32) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xffff_ffff;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}
