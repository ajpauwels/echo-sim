use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Composition {
    pub chat_id: usize,
    pub message_counter: u64,
    pub recipients: Vec<usize>,
}

impl Composition {
    pub fn new(chat_id: usize, message_counter: u64, recipients: Vec<usize>) -> Self {
        Composition {
            chat_id,
            message_counter,
            recipients,
        }
    }
}
