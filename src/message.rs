use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Clone)]
pub struct Message {
    pub id: Uuid,
    pub to: Vec<usize>,
    pub from: usize,
    pub chat_id: usize,
    pub content: String,
}
