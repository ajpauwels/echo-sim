use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Composition {
    chat_id: usize,
    recipients: Vec<usize>,
}

impl Composition {
    pub fn new(chat_id: usize, recipients: Vec<usize>) -> Self {
        Composition {
            chat_id,
            recipients,
        }
    }
}
