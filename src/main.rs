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
        if response.contains("<tool>") {
            println!("🦀 Pincer Trigger detected! Executing WASM...");
            
            // Logic to parse the tool name and input
            // For now, let's simulate a 'calc' tool execution
            let wasm_path = "skills/calc.wasm";
            if std::path::Path::new(wasm_path).exists() {
                let wasm_bytes = tokio::fs::read(wasm_path).await?;
                match pincer.run_skill(&wasm_bytes, 42) {
                    Ok(res) => {
                        let result_msg = format!("Skill Output: {}", res);
                        println!("✅ {}", result_msg);
                        history.add("assistant", &result_msg);
                    },
                    Err(e) => println!("❌ Pincer Error: {}", e),
                }
            } else {
                println!("⚠️  Skill file not found at {}", wasm_path);
            }
        }

        println!("CrabClaw 🦀: {}", response);
        history.add("assistant", &response);
    }
    Ok(())
}
