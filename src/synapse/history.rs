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
    pub fn new(max_size: usize) -> Self {
        Self { messages: VecDeque::with_capacity(max_size), max_size }
    }

    pub fn add(&mut self, role: &str, content: &str) {
        if self.messages.len() >= self.max_size { self.messages.pop_front(); }
        self.messages.push_back(Message { role: role.to_string(), content: content.to_string() });
    }
}
