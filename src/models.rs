use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq)]
pub enum AppTheme {
    Default,
    Matrix,
    Nord,
    Sunset,
    Dracula,
}

impl AppTheme {
    pub fn as_str(&self) -> &str {
        match self {
            AppTheme::Default => "Default",
            AppTheme::Matrix => "Matrix",
            AppTheme::Nord => "Nord",
            AppTheme::Sunset => "Sunset",
            AppTheme::Dracula => "Dracula",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "Matrix" => AppTheme::Matrix,
            "Nord" => AppTheme::Nord,
            "Sunset" => AppTheme::Sunset,
            "Dracula" => AppTheme::Dracula,
            _ => AppTheme::Default,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BragEntry {
    pub id: usize,
    pub timestamp: DateTime<Local>,
    pub category: String,
    pub conquest_activity: String,
    pub action_taken: String,
    pub result_impact: String,
    pub metrics_data: String,
    pub skills_demonstrated: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct BragStore {
    pub entries: Vec<BragEntry>,
}
