use std::collections::HashMap;

use chrono::{Local, NaiveDate};
use rusqlite::{OptionalExtension, params};

use super::database::Database;
use super::models::{
    DiaryEntry, Habit, Note, NoteNode, NoteNotebook, NoteSection, Project, ProjectIdea, Task,
    WeeklyGoalEntry, WeeklyPlan,
};
use super::repositories::{
    DiaryRepository, HabitRepository, NoteNodeRepository, NoteRepository, ProjectRepository,
    TaskRepository, WeeklyPlannerRepository,
};

#[derive(Clone)]
pub struct ProductivityService {
    pub db: Database,
    pub tasks: TaskRepository,
    pub habits: HabitRepository,
    pub planner: WeeklyPlannerRepository,
    pub projects: ProjectRepository,
    pub diary: DiaryRepository,
    pub note_repo: NoteRepository,
    pub nodes: NoteNodeRepository,
}

impl ProductivityService {
    pub fn new(db: Database) -> Self {
        Self {
            tasks: TaskRepository::new(db.clone()),
            habits: HabitRepository::new(db.clone()),
            planner: WeeklyPlannerRepository::new(db.clone()),
            projects: ProjectRepository::new(db.clone()),
            diary: DiaryRepository::new(db.clone()),
            note_repo: NoteRepository::new(db.clone()),
            nodes: NoteNodeRepository::new(db.clone()),
            db,
        }
    }

    pub fn bootstrap(&self) {}

    pub fn refresh_overdue_tasks(&self) {}

    pub fn get_setting(&self, key: &str, default: &str) -> String {
        self.db
            .session(|conn| {
                conn.query_row(
                    "SELECT value FROM settings WHERE key=?1",
                    params![key],
                    |row| row.get::<_, String>(0),
                )
                .optional()
            })
            .ok()
            .flatten()
            .unwrap_or_else(|| default.to_string())
    }

    pub fn set_setting(&self, key: &str, value: &str) {
        let _ = self.db.session(|conn| {
            conn.execute(
                "INSERT INTO settings(key, value) VALUES(?1, ?2) \
                 ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                params![key, value],
            )?;
            Ok(())
        });
    }

    pub fn create_task(&self, task: &Task) -> i64 {
        self.tasks.add(task)
    }

    pub fn update_task(&self, task_id: i64, task: &Task) {
        self.tasks.update(task_id, task);
    }

    pub fn delete_task(&self, task_id: i64) {
        self.tasks.delete(task_id);
    }

    pub fn create_habit(&self, habit: &Habit) -> i64 {
        self.habits.add(habit)
    }

    pub fn update_habit(&self, habit_id: i64, habit: &Habit) {
        self.habits.update(habit_id, habit);
    }

    pub fn delete_habit(&self, habit_id: i64) {
        self.habits.delete(habit_id);
    }

    pub fn get_weekly_plan(&self, week_start_date: NaiveDate) -> Option<WeeklyPlan> {
        self.planner.get_by_week_start(week_start_date)
    }

    pub fn get_diary_entry(&self, entry_date: NaiveDate) -> Option<DiaryEntry> {
        self.diary.get_by_date(entry_date)
    }

    pub fn list_diary_entries(&self) -> Vec<DiaryEntry> {
        self.diary.list()
    }

    pub fn create_diary_entry(&self, entry: &DiaryEntry) -> i64 {
        self.diary.add(entry)
    }

    pub fn update_diary_entry(&self, entry: &DiaryEntry) {
        if let Some(id) = entry.id {
            self.diary.update(id, entry);
        }
    }

    pub fn delete_diary_entry(&self, entry_id: i64) {
        self.diary.delete(entry_id);
    }

    pub fn get_or_create_weekly_plan(&self, week_start_date: NaiveDate) -> WeeklyPlan {
        if let Some(plan) = self.get_weekly_plan(week_start_date) {
            return plan;
        }
        let mut new_plan = WeeklyPlan {
            id: None,
            title: "Weekly Goals".to_string(),
            week_start_date,
            entries: Vec::new(),
            created_date: Some(Local::now().date_naive()),
        };
        new_plan.id = Some(self.planner.add(&new_plan));
        new_plan
    }

    pub fn get_weekly_plan_notes(&self, plan_id: i64) -> HashMap<i32, String> {
        self.planner.get_notes(plan_id)
    }

    pub fn save_weekly_plan_note(&self, plan_id: i64, day_of_week: i32, note: &str) {
        self.planner.upsert_note(plan_id, day_of_week, note);
    }

    pub fn create_weekly_goal_entry(&self, plan_id: i64, entry: &WeeklyGoalEntry) -> i64 {
        self.planner.add_entry(entry, plan_id)
    }

    pub fn update_weekly_goal_entry(&self, entry_id: i64, entry: &WeeklyGoalEntry) {
        self.planner.update_entry(entry_id, entry);
    }

    pub fn delete_weekly_goal_entry(&self, entry_id: i64) {
        self.planner.delete_entry(entry_id);
    }

    pub fn get_weekly_goal_entry(&self, entry_id: i64) -> Option<WeeklyGoalEntry> {
        self.planner.get_entry(entry_id)
    }

    pub fn list_projects(&self) -> Vec<Project> {
        self.projects.list()
    }

    pub fn get_project(&self, project_id: i64) -> Option<Project> {
        self.projects.get(project_id)
    }

    pub fn create_project(&self, project: &Project) -> i64 {
        self.projects.add(project)
    }

    pub fn update_project(&self, project_id: i64, project: &Project) {
        self.projects.update(project_id, project);
    }

    pub fn delete_project(&self, project_id: i64) {
        self.projects.delete(project_id);
    }

    pub fn add_project_idea(&self, project_id: i64, idea: &ProjectIdea) -> i64 {
        self.projects.add_idea(project_id, idea)
    }

    pub fn delete_project_idea(&self, idea_id: i64) {
        self.projects.delete_idea(idea_id);
    }

    // ── Notes ────────────────────────────────────────────────────────────────

    pub fn list_notebooks(&self) -> Vec<NoteNotebook> {
        self.note_repo.list_notebooks()
    }

    pub fn create_notebook(&self, nb: &NoteNotebook) -> i64 {
        self.note_repo.add_notebook(nb)
    }

    pub fn rename_notebook(&self, nb_id: i64, title: &str) {
        self.note_repo.rename_notebook(nb_id, title);
    }

    pub fn delete_notebook(&self, nb_id: i64) {
        self.note_repo.delete_notebook(nb_id);
    }

    pub fn list_sections(&self, notebook_id: i64) -> Vec<NoteSection> {
        self.note_repo.list_sections(notebook_id)
    }

    pub fn create_section(&self, section: &NoteSection) -> i64 {
        self.note_repo.add_section(section)
    }

    pub fn rename_section(&self, section_id: i64, title: &str) {
        self.note_repo.rename_section(section_id, title);
    }

    pub fn delete_section(&self, section_id: i64) {
        self.note_repo.delete_section(section_id);
    }

    pub fn list_notes(&self, section_id: i64) -> Vec<Note> {
        self.note_repo.list_notes(section_id)
    }

    pub fn get_note(&self, note_id: i64) -> Option<Note> {
        self.note_repo.get_note(note_id)
    }

    pub fn create_note(&self, note: &Note) -> i64 {
        self.note_repo.add_note(note)
    }

    pub fn update_note(&self, note_id: i64, content: &str, title: &str) {
        self.note_repo.update_note_content(note_id, content, title);
    }

    pub fn rename_note(&self, note_id: i64, title: &str) {
        self.note_repo.rename_note(note_id, title);
    }

    pub fn delete_note(&self, note_id: i64) {
        self.note_repo.delete_note(note_id);
    }

    // ── NoteNode (infinite tree) ─────────────────────────────────────────────

    pub fn get_root_nodes(&self) -> Vec<NoteNode> {
        self.nodes.get_roots()
    }

    pub fn get_node_children(&self, parent_id: i64) -> Vec<NoteNode> {
        self.nodes.get_children(parent_id)
    }

    pub fn node_has_children(&self, node_id: i64) -> bool {
        self.nodes.has_children(node_id)
    }

    pub fn get_node(&self, node_id: i64) -> Option<NoteNode> {
        self.nodes.get(node_id)
    }

    pub fn create_node(&self, node: &NoteNode) -> i64 {
        self.nodes.add(node)
    }

    pub fn update_node(&self, node_id: i64, content: &str, title: &str) {
        self.nodes.update(node_id, content, title);
    }

    pub fn rename_node(&self, node_id: i64, title: &str) {
        self.nodes.rename(node_id, title);
    }

    pub fn delete_node(&self, node_id: i64) {
        self.nodes.delete(node_id);
    }

    pub fn search_nodes(&self, query: &str) -> Vec<NoteNode> {
        self.nodes.search(query)
    }
}
