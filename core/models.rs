use chrono::NaiveDate;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskStatus {
    Todo,
    InProgress,
    Completed,
    Skipped,
    Overdue,
}

impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Skipped => "skipped",
            Self::Overdue => "overdue",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "skipped" => Self::Skipped,
            "overdue" => Self::Overdue,
            _ => Self::Todo,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Task {
    pub id: Option<i64>,
    pub title: String,
    pub description: String,
    pub status: TaskStatus,
    pub due_date: Option<NaiveDate>,
    pub total_tracked_seconds: i64,
}

impl Default for Task {
    fn default() -> Self {
        Self {
            id: None,
            title: String::new(),
            description: String::new(),
            status: TaskStatus::Todo,
            due_date: None,
            total_tracked_seconds: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Habit {
    pub id: Option<i64>,
    pub title: String,
    pub description: String,
    pub created_date: Option<NaiveDate>,
}

impl Default for Habit {
    fn default() -> Self {
        Self {
            id: None,
            title: String::new(),
            description: String::new(),
            created_date: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct WeeklyGoalEntry {
    pub id: Option<i64>,
    pub planner_id: Option<i64>,
    pub title: String,
    pub day_of_week: i32,
    pub completed: bool,
}

#[derive(Clone, Debug)]
pub struct WeeklyPlan {
    pub id: Option<i64>,
    pub title: String,
    pub week_start_date: NaiveDate,
    pub entries: Vec<WeeklyGoalEntry>,
    pub created_date: Option<NaiveDate>,
}

#[derive(Clone, Debug)]
pub struct DiaryEntry {
    pub id: Option<i64>,
    pub entry_date: NaiveDate,
    pub content: String,
}

#[derive(Clone, Debug)]
pub struct ProjectIdea {
    pub id: Option<i64>,
    pub project_id: Option<i64>,
    pub title: String,
}

#[derive(Clone, Debug)]
pub struct Project {
    pub id: Option<i64>,
    pub title: String,
    pub description: String,
    pub ideas: Vec<ProjectIdea>,
}

#[derive(Clone, Debug)]
pub struct NoteNotebook {
    pub id: Option<i64>,
    pub title: String,
    pub created_date: Option<NaiveDate>,
}

#[derive(Clone, Debug)]
pub struct NoteSection {
    pub id: Option<i64>,
    pub notebook_id: i64,
    pub title: String,
    pub sort_order: i32,
}

#[derive(Clone, Debug)]
pub struct Note {
    pub id: Option<i64>,
    pub section_id: i64,
    pub title: String,
    pub content: String,
    pub updated_at: String,
    pub sort_order: i32,
}

#[derive(Clone, Debug)]
pub struct NoteNode {
    pub id: Option<i64>,
    pub parent_id: Option<i64>,
    pub title: String,
    pub content: String,
    pub sort_order: i32,
    pub updated_at: String,
}
