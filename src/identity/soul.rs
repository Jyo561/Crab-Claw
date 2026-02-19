use serde::{Deserialize, Serialize};
use markdown_frontmatter::parse;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SoulMetadata {
    pub name: String,
    pub version: String,
}

pub struct Soul {
    pub metadata: SoulMetadata,
    pub instructions: String,
}

impl Soul {
    pub async fn load(path: &str) -> anyhow::Result<Self> {
        let content = tokio::fs::read_to_string(path).await?;
        let (frontmatter, body) = parse::<SoulMetadata>(&content)
            .map_err(|e| anyhow::anyhow!("Parse error: {:?}", e))?;
        Ok(Self { metadata: frontmatter, instructions: body.to_string() })
    }
}
