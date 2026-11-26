use nexosim::{model::Model, ports::Output};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{composition::Composition, message::Message};

#[derive(Serialize, Deserialize)]
pub struct Client {
    id: usize,
    pub message_out: Output<Message>,
}

#[Model]
impl Client {
    pub fn new(id: usize) -> Self {
        Client {
            id,
            message_out: Output::<Message>::default(),
        }
    }

    pub async fn receive(&mut self, message: Message) {
        // println!(
        //     "{} received message from {}: {}",
        //     self.id, message.from, message.content
        // );
    }

    pub async fn compose(&mut self, composition: Composition) {
        let message = Message {
            id: Uuid::new_v4(),
            to: composition.recipients,
            from: self.id,
            chat_id: composition.chat_id,
            content: "hello, world!".to_owned(),
        };
        self.message_out.send(message).await;
    }

    // pub fn id(&self) -> usize {
    //     self.id
    // }

    pub fn id_string(&self) -> String {
        format!("client_{}", self.id)
    }

    // #[nexosim(schedulable)]
    // pub async fn send(&mut self, _: Composition, cx: &Context<Self>) {
    //     let message = Message {
    //         to: self.to.clone(),
    //         from: self.id.clone(),
    //         content: "hello, world!".to_owned(),
    //     };
    //     self.message_out.send(message).await;
    //     println!("Sending message at: {}", cx.time());
    //     // cx.schedule_event(Duration::from_secs(2), schedulable!(Self::send), ())
    //     //     .unwrap();
    // }
}
