use nexosim::{model::Model, ports::Output};
use serde::{Deserialize, Serialize};

use crate::{
    composition::Composition,
    message::{ClientToProviderMessage, ProviderToClientMessage},
};

#[derive(Serialize, Deserialize)]
pub struct Client {
    id: usize,
    pub message_out: Output<ClientToProviderMessage>,
    message_counter: u64,
}

#[Model]
impl Client {
    pub fn new(id: usize) -> Self {
        Client {
            id,
            message_out: Output::<ClientToProviderMessage>::default(),
            message_counter: 0,
        }
    }

    pub async fn receive(&mut self, _: ProviderToClientMessage) {}

    pub async fn compose(&mut self, composition: Composition) {
        // Compose message
        let message = ClientToProviderMessage {
            to_id: composition.recipients,
            from_id: self.id,
            from_message_counter: self.message_counter,
            chat_id: composition.chat_id,
            chat_message_counter: composition.message_counter,
            size_bytes: 0,
        };

        // Increment message counter before sending
        self.message_counter += 1;
        self.message_out.send(message).await;
    }

    // pub fn id(&self) -> usize {
    //     self.id
    // }

    pub fn id_string(&self) -> String {
        format!("client_{}", self.id)
    }
}
