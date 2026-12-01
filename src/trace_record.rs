use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct TraceRecord {
    pub ts_secs: i64,
    pub ts_nsecs: u32,
    pub direction: Direction,
    pub client_id: usize,
    pub from_id: usize,
    pub from_message_counter: u64,
    pub provider_message_counter: u64,
    pub chat_id: usize,
    pub chat_message_counter: u64,
    pub size_bytes: u64,
}

impl TraceRecord {
    pub const SIZE: usize = 69;

    pub fn to_bytes(&self) -> [u8; Self::SIZE] {
        let mut bytes = [0u8; Self::SIZE];
        let mut at = 0;
        let mut put = |field: &[u8]| {
            bytes[at..at + field.len()].copy_from_slice(field);
            at += field.len();
        };
        put(&self.ts_secs.to_le_bytes());
        put(&self.ts_nsecs.to_le_bytes());
        put(&self.direction.to_u8().to_le_bytes());
        put(&(self.client_id as u64).to_le_bytes());
        put(&(self.from_id as u64).to_le_bytes());
        put(&self.from_message_counter.to_le_bytes());
        put(&self.provider_message_counter.to_le_bytes());
        put(&(self.chat_id as u64).to_le_bytes());
        put(&self.chat_message_counter.to_le_bytes());
        put(&self.size_bytes.to_le_bytes());
        assert_eq!(at, Self::SIZE);
        bytes
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub enum Direction {
    Provider,
    Client,
}

impl Direction {
    fn to_u8(&self) -> u8 {
        match self {
            Direction::Provider => 0u8,
            Direction::Client => 1u8,
        }
    }
}
