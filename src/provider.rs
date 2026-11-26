use nexosim::{model::Model, ports::Output, simulation::Address};
use serde::{Deserialize, Serialize};

use crate::{client::Client, message::Message};

#[derive(Default, Serialize, Deserialize)]
pub struct Provider {
    push_outs: Vec<Output<Message>>,
}

#[Model]
impl Provider {
    // pub fn new(clients: impl IntoIterator<Item = impl Into<Address<Client>>>) -> Self {
    //     let push_outs = clients
    //         .into_iter()
    //         .map(|address| {
    //             let mut output = Output::new();
    //             output.connect(Client::receive, address);
    //             output
    //         })
    //         .collect();
    //     Self { push_outs }
    // }

    pub fn add_client(&mut self, id: usize, address: impl Into<Address<Client>>) {
        let mut output = Output::new();
        output.connect(Client::receive, address);
        self.push_outs.insert(id.to_owned(), output);
    }

    pub async fn receive(&mut self, message: Message) {
        for &client_id in message.to.iter() {
            if let Some(output) = self.push_outs.get_mut(client_id) {
                output.send(message.clone()).await;
            }
        }
    }
}
