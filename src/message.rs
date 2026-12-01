use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct ClientToProviderMessage {
    pub to_id: Vec<usize>,
    pub from_id: usize,
    pub from_message_counter: u64,
    pub chat_id: usize,
    pub chat_message_counter: u64,
    pub size_bytes: u64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ProviderToClientMessage {
    pub to_id: usize,
    pub from_id: usize,
    pub from_message_counter: u64,
    pub provider_message_counter: u64,
    pub chat_id: usize,
    pub chat_message_counter: u64,
    pub size_bytes: u64,
}
