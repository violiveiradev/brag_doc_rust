use crate::models::{AiProvider, AiSettings, BragEntry};
use reqwest::blocking::Client;
use serde_json::{json, Value};
use std::error::Error;

pub fn generate_summary(entry: &BragEntry, settings: &AiSettings) -> Result<String, Box<dyn Error>> {
    let client = Client::new();

    let prompt = format!(
        "Summarize this accomplishment for a performance review. \
        Focus on the impact and skills demonstrated. Keep it concise (1-2 sentences). \
        Please answer in Brazilian Portuguese. \
        \n\nCategory: {}\nAccomplishment: {}\nAction: {}\nResult/Impact: {}\nEvidence: {}\nSkills: {}",
        entry.category, entry.accomplishment, entry.action, entry.impact, entry.evidence, entry.skills.join(", ")
    );

    match settings.provider {
        AiProvider::DeepSeek => {
            let api_key = &settings.deepseek_api_key;
            if api_key.is_empty() {
                return Err("DeepSeek API Key not set in settings".into());
            }

            let response = client
                .post("https://api.deepseek.com/chat/completions")
                .header("Authorization", format!("Bearer {}", api_key))
                .json(&json!({
                    "model": "deepseek-chat",
                    "messages": [
                        {"role": "system", "content": "You are a helpful assistant that summarizes achievements for performance reviews. Always answer in Brazilian Portuguese."},
                        {"role": "user", "content": prompt}
                    ],
                    "stream": false
                }))
                .send()?;

            if !response.status().is_success() {
                return Err(format!("DeepSeek API Error: {}", response.status()).into());
            }

            let body: Value = response.json()?;
            let summary = body["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or("No summary generated")
                .trim()
                .to_string();

            Ok(summary)
        }
        AiProvider::Ollama => {
            let url = format!("{}/api/generate", settings.ollama_url.trim_end_matches('/'));
            
            let response = client
                .post(url)
                .json(&json!({
                    "model": settings.ollama_model,
                    "prompt": format!("System: You are a helpful assistant that summarizes achievements for performance reviews. Always answer in Brazilian Portuguese.\n\nUser: {}", prompt),
                    "stream": false
                }))
                .send()?;

            if !response.status().is_success() {
                return Err(format!("Ollama API Error: {}", response.status()).into());
            }

            let body: Value = response.json()?;
            let summary = body["response"]
                .as_str()
                .unwrap_or("No summary generated")
                .trim()
                .to_string();

            Ok(summary)
        }
    }
}
