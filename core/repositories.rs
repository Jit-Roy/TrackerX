use std::collections::{HashMap, HashSet};

use chrono::{Duration, Local, NaiveDate};
use rusqlite::{Connection, OptionalExtension, Result, Row, params};

use super::database::Database;
use super::models::{
    DiaryEntry, Habit, Note, NoteNode, NoteNotebook, NoteSection, Project, ProjectIdea, Task,
    TaskStatus, WeeklyGoalEntry, WeeklyPlan,
};

fn date_str(value: Option<NaiveDate>) -> Option<String> {
    value.map(|d| d.format("%Y-%m-%d").to_string())
}

fn parse_date(s: Option<String>) -> Option<NaiveDate> {
    s.and_then(|v| NaiveDate::parse_from_str(&v, "%Y-%m-%d").ok())
}

fn now_iso_seconds() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

#[derive(Clone)]
pub struct TaskRepository {
    db: Database,
}

impl TaskRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn list(&self) -> Vec<Task> {
        self.db
            .session(|conn| {
                let mut stmt = conn.prepare(
                    "SELECT * FROM tasks ORDER BY COALESCE(due_date, '9999-12-31') ASC, id DESC",
                )?;
                let rows = stmt.query_map([], Self::row_to_task)?;
                Ok(rows.filter_map(Result::ok).collect())
            })
            .unwrap_or_default()
    }

    pub fn get(&self, task_id: i64) -> Option<Task> {
        self.db
            .session(|conn| {
                conn.query_row(
                    "SELECT * FROM tasks WHERE id=?1",
                    params![task_id],
                    Self::row_to_task,
                )
                .optional()
            })
            .ok()
            .flatten()
    }

    pub fn add(&self, task: &Task) -> i64 {
        self.db
            .session(|conn| {
                conn.execute(
                    "INSERT INTO tasks (title, description, status, due_date, tracked_seconds) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![
                        task.title,
                        task.description,
                        task.status.as_str(),
                        date_str(task.due_date),
                        task.total_tracked_seconds,
                    ],
                )?;
                Ok(conn.last_insert_rowid())
            })
            .unwrap_or(0)
    }

    pub fn update(&self, task_id: i64, task: &Task) {
        let _ = self.db.session(|conn| {
            conn.execute(
                "UPDATE tasks SET title=?1, description=?2, status=?3, due_date=?4, tracked_seconds=?5 WHERE id=?6",
                params![
                    task.title,
                    task.description,
                    task.status.as_str(),
                    date_str(task.due_date),
                    task.total_tracked_seconds,
                    task_id,
                ],
            )?;
            Ok(())
        });
    }

    pub fn delete(&self, task_id: i64) {
        let _ = self.db.session(|conn| {
            conn.execute("DELETE FROM tasks WHERE id=?1", params![task_id])?;
            Ok(())
        });
    }

    pub fn mark_completed(&self, task_id: i64) {
        let _ = self.db.session(|conn| {
            conn.execute(
                "UPDATE tasks SET status=?1 WHERE id=?2",
                params![TaskStatus::Completed.as_str(), task_id],
            )?;
            Ok(())
        });
    }

    pub fn mark_skipped(&self, task_id: i64) {
        let _ = self.db.session(|conn| {
            conn.execute(
                "UPDATE tasks SET status=?1 WHERE id=?2",
                params![TaskStatus::Skipped.as_str(), task_id],
            )?;
            Ok(())
        });
    }

    pub fn carry_forward(&self) {
        let tomorrow = (Local::now().date_naive() + Duration::days(1))
            .format("%Y-%m-%d")
            .to_string();
        let _ = self.db.session(|conn| {
            conn.execute(
                "UPDATE tasks SET due_date=?1 WHERE status!=?2 AND status!=?3",
                params![
                    tomorrow,
                    TaskStatus::Completed.as_str(),
                    TaskStatus::Skipped.as_str(),
                ],
            )?;
            Ok(())
        });
    }

    fn row_to_task(row: &Row<'_>) -> Result<Task> {
        let status_s: String = row.get("status")?;
        let due_s: Option<String> = row.get("due_date")?;
        let tracked: Option<i64> = row.get("tracked_seconds")?;
        Ok(Task {
            id: Some(row.get("id")?),
            title: row.get("title")?,
            description: row.get::<_, Option<String>>("description")?.unwrap_or_default(),
            status: TaskStatus::from_str(&status_s),
            due_date: parse_date(due_s),
            total_tracked_seconds: tracked.unwrap_or(0),
        })
    }
}

#[derive(Clone)]
pub struct HabitRepository {
    db: Database,
}

impl HabitRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn list(&self) -> Vec<Habit> {
        self.db
            .session(|conn| {
                let mut stmt = conn.prepare("SELECT * FROM habits ORDER BY created_date DESC")?;
                let rows = stmt.query_map([], Self::row_to_habit)?;
                Ok(rows.filter_map(Result::ok).collect())
            })
            .unwrap_or_default()
    }

    pub fn get(&self, habit_id: i64) -> Option<Habit> {
        self.db
            .session(|conn| {
                conn.query_row(
                    "SELECT * FROM habits WHERE id=?1",
                    params![habit_id],
                    Self::row_to_habit,
                )
                .optional()
            })
            .ok()
            .flatten()
    }

    pub fn add(&self, habit: &Habit) -> i64 {
        let created = habit
            .created_date
            .unwrap_or_else(|| Local::now().date_naive());
        self.db
            .session(|conn| {
                conn.execute(
                    "INSERT INTO habits (title, description, created_date) VALUES (?1, ?2, ?3)",
                    params![habit.title, habit.description, date_str(Some(created))],
                )?;
                Ok(conn.last_insert_rowid())
            })
            .unwrap_or(0)
    }

    pub fn update(&self, habit_id: i64, habit: &Habit) {
        let _ = self.db.session(|conn| {
            conn.execute(
                "UPDATE habits SET title=?1, description=?2 WHERE id=?3",
                params![habit.title, habit.description, habit_id],
            )?;
            Ok(())
        });
    }

    pub fn delete(&self, habit_id: i64) {
        let _ = self.db.session(|conn| {
            conn.execute("DELETE FROM habits WHERE id=?1", params![habit_id])?;
            Ok(())
        });
    }

    pub fn mark_completed(&self, habit_id: i64, completion_date: Option<NaiveDate>) {
        let d = completion_date.unwrap_or_else(|| Local::now().date_naive());
        let _ = self.db.session(|conn| {
            conn.execute(
                "INSERT OR IGNORE INTO habit_completions (habit_id, completion_date) VALUES (?1, ?2)",
                params![habit_id, date_str(Some(d))],
            )?;
            Ok(())
        });
    }

    pub fn unmark_completed(&self, habit_id: i64, completion_date: Option<NaiveDate>) {
        let d = completion_date.unwrap_or_else(|| Local::now().date_naive());
        let _ = self.db.session(|conn| {
            conn.execute(
                "DELETE FROM habit_completions WHERE habit_id=?1 AND completion_date=?2",
                params![habit_id, date_str(Some(d))],
            )?;
            Ok(())
        });
    }

    pub fn get_completions(
        &self,
        habit_id: i64,
        start_date: NaiveDate,
        end_date: NaiveDate,
    ) -> HashSet<NaiveDate> {
        self.db
            .session(|conn| {
                let mut stmt = conn.prepare(
                    "SELECT completion_date FROM habit_completions WHERE habit_id=?1 AND completion_date BETWEEN ?2 AND ?3 ORDER BY completion_date",
                )?;
                let rows = stmt.query_map(
                    params![habit_id, date_str(Some(start_date)), date_str(Some(end_date))],
                    |row| row.get::<_, String>(0),
                )?;
                let mut out = HashSet::new();
                for r in rows.flatten() {
                    if let Some(d) = parse_date(Some(r)) {
                        out.insert(d);
                    }
                }
                Ok(out)
            })
            .unwrap_or_default()
    }

    fn row_to_habit(row: &Row<'_>) -> Result<Habit> {
        let created_s: Option<String> = row.get("created_date")?;
        Ok(Habit {
            id: Some(row.get("id")?),
            title: row.get("title")?,
            description: row.get::<_, Option<String>>("description")?.unwrap_or_default(),
            created_date: parse_date(created_s),
        })
    }
}

#[derive(Clone)]
pub struct WeeklyPlannerRepository {
    db: Database,
}

impl WeeklyPlannerRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn get_by_week_start(&self, week_start_date: NaiveDate) -> Option<WeeklyPlan> {
        self.db
            .session(|conn| {
                let plan_opt = conn
                    .query_row(
                        "SELECT * FROM weekly_plans WHERE week_start_date = ?1",
                        params![date_str(Some(week_start_date))],
                        Self::row_to_plan,
                    )
                    .optional()?;
                if let Some(mut plan) = plan_opt {
                    if let Some(pid) = plan.id {
                        plan.entries = Self::list_entries_conn(conn, pid)?;
                    }
                    Ok(Some(plan))
                } else {
                    Ok(None)
                }
            })
            .ok()
            .flatten()
    }

    pub fn get_notes(&self, plan_id: i64) -> HashMap<i32, String> {
        self.db
            .session(|conn| {
                let mut stmt = conn.prepare(
                    "SELECT day_of_week, note FROM weekly_plan_notes WHERE plan_id = ?1",
                )?;
                let rows = stmt.query_map(params![plan_id], |row| {
                    Ok((
                        row.get::<_, i32>(0)?,
                        row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    ))
                })?;
                let mut map = HashMap::new();
                for (dow, note) in rows.flatten() {
                    map.insert(dow, note);
                }
                Ok(map)
            })
            .unwrap_or_default()
    }

    pub fn upsert_note(&self, plan_id: i64, day_of_week: i32, note: &str) {
        let _ = self.db.session(|conn| {
            if note.trim().is_empty() {
                conn.execute(
                    "DELETE FROM weekly_plan_notes WHERE plan_id = ?1 AND day_of_week = ?2",
                    params![plan_id, day_of_week],
                )?;
            } else {
                conn.execute(
                    "INSERT INTO weekly_plan_notes (plan_id, day_of_week, note) VALUES (?1, ?2, ?3) \
                     ON CONFLICT(plan_id, day_of_week) DO UPDATE SET note = excluded.note",
                    params![plan_id, day_of_week, note],
                )?;
            }
            Ok(())
        });
    }

    pub fn add(&self, plan: &WeeklyPlan) -> i64 {
        let created = plan
            .created_date
            .unwrap_or_else(|| Local::now().date_naive());
        self.db
            .session(|conn| {
                conn.execute(
                    "INSERT INTO weekly_plans (title, week_start_date, created_date) VALUES (?1, ?2, ?3)",
                    params![
                        plan.title,
                        date_str(Some(plan.week_start_date)),
                        date_str(Some(created)),
                    ],
                )?;
                let plan_id = conn.last_insert_rowid();
                for entry in &plan.entries {
                    Self::add_entry_conn(conn, entry, plan_id)?;
                }
                Ok(plan_id)
            })
            .unwrap_or(0)
    }

    pub fn get_entry(&self, entry_id: i64) -> Option<WeeklyGoalEntry> {
        self.db
            .session(|conn| {
                conn.query_row(
                    "SELECT * FROM weekly_plan_entries WHERE id=?1",
                    params![entry_id],
                    Self::row_to_goal_entry,
                )
                .optional()
            })
            .ok()
            .flatten()
    }

    pub fn add_entry(&self, entry: &WeeklyGoalEntry, plan_id: i64) -> i64 {
        self.db
            .session(|conn| Self::add_entry_conn(conn, entry, plan_id))
            .unwrap_or(0)
    }

    pub fn update_entry(&self, entry_id: i64, entry: &WeeklyGoalEntry) {
        let _ = self.db.session(|conn| {
            conn.execute(
                "UPDATE weekly_plan_entries SET title=?1, day_of_week=?2, completed=?3 WHERE id=?4",
                params![
                    entry.title,
                    entry.day_of_week,
                    if entry.completed { 1 } else { 0 },
                    entry_id,
                ],
            )?;
            Ok(())
        });
    }

    pub fn delete_entry(&self, entry_id: i64) {
        let _ = self.db.session(|conn| {
            conn.execute(
                "DELETE FROM weekly_plan_entries WHERE id=?1",
                params![entry_id],
            )?;
            Ok(())
        });
    }

    fn list_entries_conn(conn: &Connection, plan_id: i64) -> Result<Vec<WeeklyGoalEntry>> {
        let mut stmt = conn.prepare(
            "SELECT * FROM weekly_plan_entries WHERE plan_id=?1 ORDER BY day_of_week, id",
        )?;
        let rows = stmt.query_map(params![plan_id], Self::row_to_goal_entry)?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    fn add_entry_conn(
        conn: &Connection,
        entry: &WeeklyGoalEntry,
        plan_id: i64,
    ) -> Result<i64> {
        conn.execute(
            "INSERT INTO weekly_plan_entries (plan_id, day_of_week, title, completed) VALUES (?1, ?2, ?3, ?4)",
            params![
                plan_id,
                entry.day_of_week,
                entry.title,
                if entry.completed { 1 } else { 0 },
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    fn row_to_plan(row: &Row<'_>) -> Result<WeeklyPlan> {
        let ws: String = row.get("week_start_date")?;
        let cd: Option<String> = row.get("created_date")?;
        Ok(WeeklyPlan {
            id: Some(row.get("id")?),
            title: row.get("title")?,
            week_start_date: parse_date(Some(ws)).unwrap_or_else(|| Local::now().date_naive()),
            entries: Vec::new(),
            created_date: parse_date(cd),
        })
    }

    fn row_to_goal_entry(row: &Row<'_>) -> Result<WeeklyGoalEntry> {
        let comp: i32 = row.get("completed")?;
        Ok(WeeklyGoalEntry {
            id: Some(row.get("id")?),
            planner_id: Some(row.get("plan_id")?),
            title: row.get("title")?,
            day_of_week: row.get("day_of_week")?,
            completed: comp != 0,
        })
    }
}

#[derive(Clone)]
pub struct DiaryRepository {
    db: Database,
}

impl DiaryRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn list(&self) -> Vec<DiaryEntry> {
        self.db
            .session(|conn| {
                let mut stmt = conn.prepare("SELECT * FROM diary_entries ORDER BY entry_date DESC")?;
                let rows = stmt.query_map([], Self::row_to_entry)?;
                Ok(rows.filter_map(Result::ok).collect())
            })
            .unwrap_or_default()
    }

    pub fn get_by_date(&self, entry_date: NaiveDate) -> Option<DiaryEntry> {
        self.db
            .session(|conn| {
                conn.query_row(
                    "SELECT * FROM diary_entries WHERE entry_date = ?1",
                    params![date_str(Some(entry_date))],
                    Self::row_to_entry,
                )
                .optional()
            })
            .ok()
            .flatten()
    }

    pub fn add(&self, entry: &DiaryEntry) -> i64 {
        self.db
            .session(|conn| {
                conn.execute(
                    "INSERT INTO diary_entries (entry_date, content) VALUES (?1, ?2)",
                    params![date_str(Some(entry.entry_date)), entry.content],
                )?;
                Ok(conn.last_insert_rowid())
            })
            .unwrap_or(0)
    }

    pub fn update(&self, entry_id: i64, entry: &DiaryEntry) {
        let _ = self.db.session(|conn| {
            conn.execute(
                "UPDATE diary_entries SET content = ?1 WHERE id = ?2",
                params![entry.content, entry_id],
            )?;
            Ok(())
        });
    }

    pub fn delete(&self, entry_id: i64) {
        let _ = self.db.session(|conn| {
            conn.execute("DELETE FROM diary_entries WHERE id = ?1", params![entry_id])?;
            Ok(())
        });
    }

    fn row_to_entry(row: &Row<'_>) -> Result<DiaryEntry> {
        let ds: String = row.get("entry_date")?;
        Ok(DiaryEntry {
            id: Some(row.get("id")?),
            entry_date: parse_date(Some(ds)).unwrap_or_else(|| Local::now().date_naive()),
            content: row.get("content")?,
        })
    }
}

#[derive(Clone)]
pub struct ProjectRepository {
    db: Database,
}

impl ProjectRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn list(&self) -> Vec<Project> {
        self.db
            .session(|conn| {
                let mut stmt = conn.prepare("SELECT * FROM projects ORDER BY id DESC")?;
                let mut projects: Vec<Project> =
                    stmt.query_map([], Self::row_to_project)?
                        .filter_map(Result::ok)
                        .collect();
                for p in &mut projects {
                    if let Some(pid) = p.id {
                        p.ideas = Self::list_ideas_conn(conn, pid)?;
                    }
                }
                Ok(projects)
            })
            .unwrap_or_default()
    }

    pub fn get(&self, project_id: i64) -> Option<Project> {
        self.db
            .session(|conn| {
                let proj_opt = conn
                    .query_row(
                        "SELECT * FROM projects WHERE id=?1",
                        params![project_id],
                        Self::row_to_project,
                    )
                    .optional()?;
                if let Some(mut proj) = proj_opt {
                    proj.ideas = Self::list_ideas_conn(conn, project_id)?;
                    Ok(Some(proj))
                } else {
                    Ok(None)
                }
            })
            .ok()
            .flatten()
    }

    pub fn add(&self, project: &Project) -> i64 {
        self.db
            .session(|conn| {
                conn.execute(
                    "INSERT INTO projects (title, description) VALUES (?1, ?2)",
                    params![project.title, project.description],
                )?;
                Ok(conn.last_insert_rowid())
            })
            .unwrap_or(0)
    }

    pub fn update(&self, project_id: i64, project: &Project) {
        let _ = self.db.session(|conn| {
            conn.execute(
                "UPDATE projects SET title=?1, description=?2 WHERE id=?3",
                params![project.title, project.description, project_id],
            )?;
            Ok(())
        });
    }

    pub fn delete(&self, project_id: i64) {
        let _ = self.db.session(|conn| {
            conn.execute("DELETE FROM projects WHERE id=?1", params![project_id])?;
            Ok(())
        });
    }

    pub fn add_idea(&self, project_id: i64, idea: &ProjectIdea) -> i64 {
        self.db
            .session(|conn| {
                conn.execute(
                    "INSERT INTO project_ideas (project_id, title) VALUES (?1, ?2)",
                    params![project_id, idea.title],
                )?;
                Ok(conn.last_insert_rowid())
            })
            .unwrap_or(0)
    }

    pub fn delete_idea(&self, idea_id: i64) {
        let _ = self.db.session(|conn| {
            conn.execute("DELETE FROM project_ideas WHERE id=?1", params![idea_id])?;
            Ok(())
        });
    }

    fn list_ideas_conn(conn: &Connection, project_id: i64) -> Result<Vec<ProjectIdea>> {
        let mut stmt =
            conn.prepare("SELECT * FROM project_ideas WHERE project_id=?1 ORDER BY id DESC")?;
        let rows = stmt.query_map(params![project_id], Self::row_to_project_idea)?;
        Ok(rows.filter_map(Result::ok).collect())
    }

    fn row_to_project(row: &Row<'_>) -> Result<Project> {
        Ok(Project {
            id: Some(row.get("id")?),
            title: row.get("title")?,
            description: row.get::<_, Option<String>>("description")?.unwrap_or_default(),
            ideas: Vec::new(),
        })
    }

    fn row_to_project_idea(row: &Row<'_>) -> Result<ProjectIdea> {
        Ok(ProjectIdea {
            id: Some(row.get("id")?),
            project_id: Some(row.get("project_id")?),
            title: row.get("title")?,
        })
    }
}

#[derive(Clone)]
pub struct NoteRepository {
    db: Database,
}

impl NoteRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn list_notebooks(&self) -> Vec<NoteNotebook> {
        self.db
            .session(|conn| {
                let mut stmt = conn.prepare(
                    "SELECT * FROM note_notebooks ORDER BY created_date ASC, id ASC",
                )?;
                let rows = stmt.query_map([], |row| {
                    let cs: Option<String> = row.get("created_date")?;
                    Ok(NoteNotebook {
                        id: Some(row.get("id")?),
                        title: row.get("title")?,
                        created_date: parse_date(cs),
                    })
                })?;
                Ok(rows.filter_map(Result::ok).collect())
            })
            .unwrap_or_default()
    }

    pub fn add_notebook(&self, nb: &NoteNotebook) -> i64 {
        let created = nb.created_date.unwrap_or_else(|| Local::now().date_naive());
        self.db
            .session(|conn| {
                conn.execute(
                    "INSERT INTO note_notebooks (title, created_date) VALUES (?1, ?2)",
                    params![nb.title, date_str(Some(created))],
                )?;
                Ok(conn.last_insert_rowid())
            })
            .unwrap_or(0)
    }

    pub fn rename_notebook(&self, nb_id: i64, title: &str) {
        let _ = self.db.session(|conn| {
            conn.execute(
                "UPDATE note_notebooks SET title=?1 WHERE id=?2",
                params![title, nb_id],
            )?;
            Ok(())
        });
    }

    pub fn delete_notebook(&self, nb_id: i64) {
        let _ = self.db.session(|conn| {
            conn.execute("DELETE FROM note_notebooks WHERE id=?1", params![nb_id])?;
            Ok(())
        });
    }

    pub fn list_sections(&self, notebook_id: i64) -> Vec<NoteSection> {
        self.db
            .session(|conn| {
                let mut stmt = conn.prepare(
                    "SELECT * FROM note_sections WHERE notebook_id=?1 ORDER BY sort_order ASC, id ASC",
                )?;
                let rows = stmt.query_map(params![notebook_id], |row| {
                    Ok(NoteSection {
                        id: Some(row.get("id")?),
                        notebook_id: row.get("notebook_id")?,
                        title: row.get("title")?,
                        sort_order: row.get("sort_order")?,
                    })
                })?;
                Ok(rows.filter_map(Result::ok).collect())
            })
            .unwrap_or_default()
    }

    pub fn add_section(&self, section: &NoteSection) -> i64 {
        self.db
            .session(|conn| {
                conn.execute(
                    "INSERT INTO note_sections (notebook_id, title, sort_order) VALUES (?1, ?2, ?3)",
                    params![section.notebook_id, section.title, section.sort_order],
                )?;
                Ok(conn.last_insert_rowid())
            })
            .unwrap_or(0)
    }

    pub fn rename_section(&self, section_id: i64, title: &str) {
        let _ = self.db.session(|conn| {
            conn.execute(
                "UPDATE note_sections SET title=?1 WHERE id=?2",
                params![title, section_id],
            )?;
            Ok(())
        });
    }

    pub fn delete_section(&self, section_id: i64) {
        let _ = self.db.session(|conn| {
            conn.execute("DELETE FROM note_sections WHERE id=?1", params![section_id])?;
            Ok(())
        });
    }

    pub fn list_notes(&self, section_id: i64) -> Vec<Note> {
        self.db
            .session(|conn| {
                let mut stmt = conn.prepare(
                    "SELECT * FROM notes WHERE section_id=?1 ORDER BY sort_order ASC, id ASC",
                )?;
                let rows = stmt.query_map(params![section_id], Self::row_to_note)?;
                Ok(rows.filter_map(Result::ok).collect())
            })
            .unwrap_or_default()
    }

    pub fn get_note(&self, note_id: i64) -> Option<Note> {
        self.db
            .session(|conn| {
                conn.query_row(
                    "SELECT * FROM notes WHERE id=?1",
                    params![note_id],
                    Self::row_to_note,
                )
                .optional()
            })
            .ok()
            .flatten()
    }

    pub fn add_note(&self, note: &Note) -> i64 {
        let ts = if note.updated_at.is_empty() {
            now_iso_seconds()
        } else {
            note.updated_at.clone()
        };
        self.db
            .session(|conn| {
                conn.execute(
                    "INSERT INTO notes (section_id, title, content, updated_at, sort_order) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![note.section_id, note.title, note.content, ts, note.sort_order],
                )?;
                Ok(conn.last_insert_rowid())
            })
            .unwrap_or(0)
    }

    pub fn update_note_content(&self, note_id: i64, content: &str, title: &str) {
        let ts = now_iso_seconds();
        let _ = self.db.session(|conn| {
            conn.execute(
                "UPDATE notes SET content=?1, title=?2, updated_at=?3 WHERE id=?4",
                params![content, title, ts, note_id],
            )?;
            Ok(())
        });
    }

    pub fn rename_note(&self, note_id: i64, title: &str) {
        let ts = now_iso_seconds();
        let _ = self.db.session(|conn| {
            conn.execute(
                "UPDATE notes SET title=?1, updated_at=?2 WHERE id=?3",
                params![title, ts, note_id],
            )?;
            Ok(())
        });
    }

    pub fn delete_note(&self, note_id: i64) {
        let _ = self.db.session(|conn| {
            conn.execute("DELETE FROM notes WHERE id=?1", params![note_id])?;
            Ok(())
        });
    }

    fn row_to_note(row: &Row<'_>) -> Result<Note> {
        Ok(Note {
            id: Some(row.get("id")?),
            section_id: row.get("section_id")?,
            title: row.get("title")?,
            content: row.get::<_, Option<String>>("content")?.unwrap_or_default(),
            updated_at: row.get::<_, Option<String>>("updated_at")?.unwrap_or_default(),
            sort_order: row.get("sort_order")?,
        })
    }
}

#[derive(Clone)]
pub struct NoteNodeRepository {
    db: Database,
}

impl NoteNodeRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn get_roots(&self) -> Vec<NoteNode> {
        self.db
            .session(|conn| {
                let mut stmt = conn.prepare(
                    "SELECT * FROM note_nodes WHERE parent_id IS NULL ORDER BY sort_order, id",
                )?;
                let rows = stmt.query_map([], Self::to_node)?;
                Ok(rows.filter_map(Result::ok).collect())
            })
            .unwrap_or_default()
    }

    pub fn get_children(&self, parent_id: i64) -> Vec<NoteNode> {
        self.db
            .session(|conn| {
                let mut stmt = conn.prepare(
                    "SELECT * FROM note_nodes WHERE parent_id=?1 ORDER BY sort_order, id",
                )?;
                let rows = stmt.query_map(params![parent_id], Self::to_node)?;
                Ok(rows.filter_map(Result::ok).collect())
            })
            .unwrap_or_default()
    }

    pub fn has_children(&self, node_id: i64) -> bool {
        self.db
            .session(|conn| {
                let count: i64 = conn.query_row(
                    "SELECT COUNT(*) FROM note_nodes WHERE parent_id=?1",
                    params![node_id],
                    |row| row.get(0),
                )?;
                Ok(count > 0)
            })
            .unwrap_or(false)
    }

    pub fn get(&self, node_id: i64) -> Option<NoteNode> {
        self.db
            .session(|conn| {
                conn.query_row(
                    "SELECT * FROM note_nodes WHERE id=?1",
                    params![node_id],
                    Self::to_node,
                )
                .optional()
            })
            .ok()
            .flatten()
    }

    pub fn add(&self, node: &NoteNode) -> i64 {
        let ts = if node.updated_at.is_empty() {
            now_iso_seconds()
        } else {
            node.updated_at.clone()
        };
        self.db
            .session(|conn| {
                conn.execute(
                    "INSERT INTO note_nodes (parent_id, title, content, sort_order, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![node.parent_id, node.title, node.content, node.sort_order, ts],
                )?;
                Ok(conn.last_insert_rowid())
            })
            .unwrap_or(0)
    }

    pub fn update(&self, node_id: i64, content: &str, title: &str) {
        let ts = now_iso_seconds();
        let _ = self.db.session(|conn| {
            conn.execute(
                "UPDATE note_nodes SET content=?1, title=?2, updated_at=?3 WHERE id=?4",
                params![content, title, ts, node_id],
            )?;
            Ok(())
        });
    }

    pub fn rename(&self, node_id: i64, title: &str) {
        let ts = now_iso_seconds();
        let _ = self.db.session(|conn| {
            conn.execute(
                "UPDATE note_nodes SET title=?1, updated_at=?2 WHERE id=?3",
                params![title, ts, node_id],
            )?;
            Ok(())
        });
    }

    pub fn delete(&self, node_id: i64) {
        let _ = self.db.session(|conn| {
            conn.execute("DELETE FROM note_nodes WHERE id=?1", params![node_id])?;
            Ok(())
        });
    }

    pub fn search(&self, query: &str) -> Vec<NoteNode> {
        let pat = format!("%{query}%");
        self.db
            .session(|conn| {
                let mut stmt = conn.prepare(
                    "SELECT * FROM note_nodes WHERE title LIKE ?1 ORDER BY title",
                )?;
                let rows = stmt.query_map(params![pat], Self::to_node)?;
                Ok(rows.filter_map(Result::ok).collect())
            })
            .unwrap_or_default()
    }

    fn to_node(row: &Row<'_>) -> Result<NoteNode> {
        Ok(NoteNode {
            id: Some(row.get("id")?),
            parent_id: row.get("parent_id")?,
            title: row.get("title")?,
            content: row.get::<_, Option<String>>("content")?.unwrap_or_default(),
            sort_order: row.get("sort_order")?,
            updated_at: row.get::<_, Option<String>>("updated_at")?.unwrap_or_default(),
        })
    }
}
