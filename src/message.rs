use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Message {
    pub to: Vec<usize>,
    pub from: usize,
    pub content: String,
}
