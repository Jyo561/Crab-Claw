use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Message {
    pub role: String,
    pub content: String,
}

pub struct History {
    pub messages: VecDeque<Message>,
    max_size: usize,
}

impl History {
    pub fn add(&mut self, role: &str, content: &str) {
        // ERROR FIX: Prevent massive strings from killing RAM
        let safe_content = if content.len() > 2000 {
            format!("{}... [Truncated for Memory Safety]", &content[..2000])
        } else {
            content.to_string()
        };

        if self.messages.len() >= self.max_size {
            self.messages.pop_front();
        }
        self.messages.push_back(Message {
            role: role.to_string(),
            content: safe_content,
        });
    }
}
