use teloxide::prelude::*;
use anyhow::Result;

pub struct TelegramAntenna {
    bot: Bot,
}

impl TelegramAntenna {
    pub fn new(token: String) -> Self {
        Self {
            bot: Bot::new(token),
        }
    }

    /// This is the main listener loop for Telegram
    pub async fn start_listening<F, Fut>(self, handler: F) -> Result<()>
    where
        F: Fn(String) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<String>> + Send,
    {
        println!("📡 Antennae: Telegram Listener active...");
        
        // Teloxide functional bot logic
        teloxide::repl(self.bot, move |bot: Bot, msg: Message| {
            let handler = std::sync::Arc::new(handler);
            async move {
                if let Some(text) = msg.text() {
                    // Send to the CrabClaw Brain
                    match handler(text.to_string()).await {
                        Ok(response) => {
                            bot.send_message(msg.chat.id, response).await?;
                        }
                        Err(e) => {
                            bot.send_message(msg.chat.id, format!("❌ Kernel Error: {}", e)).await?;
                        }
                    }
                }
                respond(())
            }
        })
        .await;
        
        Ok(())
    }
}
