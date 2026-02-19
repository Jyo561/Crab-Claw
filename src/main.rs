mod identity;
mod synapse;
mod pincer;
mod transport;

use std::io::{self, Write};
use identity::soul::Soul;
use synapse::history::History;
use synapse::provider::AnthropicProvider;
use pincer::executor::PincerExecutor;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    let soul = Soul::load("souls/default_soul.md").await?;
    let mut history = History::new(10);
    let brain = AnthropicProvider::new(std::env::var("ANTHROPIC_API_KEY")?);
    let pincer = PincerExecutor::new();

    println!("🦀 CrabClaw Kernel v0.1.0 Active.");

    loop {
        print!("User 👤: ");
        io::stdout().flush()?;
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();
        if input == "exit" { break; }

        history.add("user", input);
        
        // Step A: Inference
        let system_prompt = soul.assemble_system_prompt();
        let response = brain.complete(&system_prompt, history.messages.iter().cloned().collect()).await?;

        // Step B: The Reflex (Detecting Tool Calls)
        // Check if the AI wants to use a pincer. Example: <tool>calc(10)</tool>
        // src/main.rs (inside the handler loop)
// REPLACE the old slicing logic with this:

        if let Some(start_tag) = response.find("<tool>") {
            if let Some(end_tag) = response.find("</tool>") {
                let tool_content = &response[start_tag + 6..end_tag];
        
                // Use a safe split instead of hard-coded numbers
                let parts: Vec<&str> = tool_content.split('(').collect();
                if parts.len() >= 2 {
                    let tool_name = parts[0].trim();
                    let tool_arg = parts[1].trim_matches(|c| c == ')' || c == ' ');
            
                    if let Ok(val) = tool_arg.parse::<i32>() {
                        // Now safely run the pincer
                        println!("Executing skill: {} with arg: {}", tool_name, val);
                        // ... load wasm and run ...
                    }
                }
            }
        }
        println!("CrabClaw 🦀: {}", response);
        history.add("assistant", &response);
    }
    Ok(())
}
