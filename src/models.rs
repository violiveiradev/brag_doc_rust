use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq)]
pub enum AppTheme {
    Default,
    Matrix,
    Nord,
    Sunset,
    Dracula,
    Cyberpunk,
    Forest,
    Synthwave,
}

impl AppTheme {
    pub fn as_str(&self) -> &str {
        match self {
            AppTheme::Default => "Default",
            AppTheme::Matrix => "Matrix",
            AppTheme::Nord => "Nord",
            AppTheme::Sunset => "Sunset",
            AppTheme::Dracula => "Dracula",
            AppTheme::Cyberpunk => "Cyberpunk",
            AppTheme::Forest => "Forest",
            AppTheme::Synthwave => "Synthwave",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "Matrix" => AppTheme::Matrix,
            "Nord" => AppTheme::Nord,
            "Sunset" => AppTheme::Sunset,
            "Dracula" => AppTheme::Dracula,
            "Cyberpunk" => AppTheme::Cyberpunk,
            "Forest" => AppTheme::Forest,
            "Synthwave" => AppTheme::Synthwave,
            _ => AppTheme::Default,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BragEntry {
    pub id: usize,
    pub timestamp: DateTime<Local>,
    pub category: String,
    pub accomplishment: String,
    pub action: String,
    pub impact: String,
    pub evidence: String,
    #[serde(default)]
    pub ai_summary: String,
    pub skills: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum AiProvider {
    DeepSeek,
    Ollama,
}

impl AiProvider {
    pub fn as_str(&self) -> &str {
        match self {
            AiProvider::DeepSeek => "DeepSeek",
            AiProvider::Ollama => "Ollama",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "Ollama" => AiProvider::Ollama,
            _ => AiProvider::DeepSeek,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct BragStore {
    pub entries: Vec<BragEntry>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AiSettings {
    pub provider: AiProvider,
    pub deepseek_api_key: String,
    pub ollama_url: String,
    pub ollama_model: String,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            provider: AiProvider::DeepSeek,
            deepseek_api_key: String::new(),
            ollama_url: "http://localhost:11434".to_string(),
            ollama_model: "llama3".to_string(),
        }
    }
}
