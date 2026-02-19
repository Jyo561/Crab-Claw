use reqwest::Client;
use serde_json::json;
use crate::synapse::history::Message;

pub struct AnthropicProvider {
    client: Client,
    api_key: String,
}

impl AnthropicProvider {
    pub fn new(api_key: String) -> Self {
        Self { client: Client::new(), api_key }
    }

    pub async fn complete(&self, system: &str, history: Vec<Message>) -> anyhow::Result<String> {
        let res = self.client.post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&json!({
                "model": "claude-3-5-sonnet-20240620",
                "max_tokens": 1024,
                "system": system,
                "messages": history
            })).send().await?;

        let body: serde_json::Value = res.json().await?;
        Ok(body["content"][0]["text"].as_str().unwrap_or("Error").to_string())
    }
}
