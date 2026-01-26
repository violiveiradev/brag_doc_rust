use crate::models::BragEntry;
use reqwest::blocking::Client;
use serde_json::{json, Value};
use std::env;
use std::error::Error;

pub fn generate_summary(entry: &BragEntry) -> Result<String, Box<dyn Error>> {
    let api_key = env::var("DEEPSEEK_API_KEY").map_err(|_| "DEEPSEEK_API_KEY not set")?;
    let client = Client::new();

    let prompt = format!(
        "Summarize this accomplishment for a performance review. \
        Focus on the impact and skills demonstrated. Keep it concise (1-2 sentences). \
        Please answer in Brazilian Portuguese. \
        \n\nCategory: {}\nAccomplishment: {}\nAction: {}\nResult/Impact: {}\nEvidence: {}\nSkills: {}",
        entry.category, entry.accomplishment, entry.action, entry.impact, entry.evidence, entry.skills.join(", ")
    );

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
        return Err(format!("API Error: {}", response.status()).into());
    }

    let body: Value = response.json()?;
    let summary = body["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("No summary generated")
        .trim()
        .to_string();

    Ok(summary)
}
