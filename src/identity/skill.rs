use serde::{Deserialize, Serialize};
use markdown_frontmatter::parse;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SkillMetadata {
    pub name: String,
    pub description: String,
    pub wasm_path: String,
}

pub struct Skill {
    pub metadata: SkillMetadata,
}

impl Skill {
    pub async fn load(path: &str) -> anyhow::Result<Self> {
        let content = tokio::fs::read_to_string(path).await?;
        let (frontmatter, _) = parse::<SkillMetadata>(&content)
            .map_err(|e| anyhow::anyhow!("Skill parse error: {:?}", e))?;
        Ok(Self { metadata: frontmatter })
    }
}
