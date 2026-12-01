use std::time::Duration;

use nexosim::{
    model::{Context, Model, schedulable},
    ports::Output,
    simulation::Address,
};
use rand::Rng;
use rand_distr::Distribution;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{
    client::Client,
    message::{ClientToProviderMessage, ProviderToClientMessage},
    trace_record::{Direction, TraceRecord},
};

#[derive(Default, Serialize, Deserialize)]
pub struct Provider<D, R> {
    message_counter: u64,
    push_outs: Vec<Output<ProviderToClientMessage>>,
    pub trace_out: Output<TraceRecord>,
    sojourn_distribution: D,
    rng: R,
}

#[Model]
impl<D, R> Provider<D, R>
where
    D: Distribution<f64> + Send + Serialize + DeserializeOwned + 'static,
    R: Rng + Send + Serialize + DeserializeOwned + 'static,
{
    pub fn new(sojourn_distribution: D, rng: R) -> Self {
        Self {
            message_counter: 0,
            push_outs: Vec::default(),
            trace_out: Output::default(),
            sojourn_distribution,
            rng,
        }
    }

    pub fn add_client(&mut self, id: usize, address: impl Into<Address<Client>>) {
        let mut output = Output::new();
        output.connect(Client::receive, address);
        self.push_outs.insert(id.to_owned(), output);
    }

    pub async fn receive(&mut self, message: ClientToProviderMessage, cx: &Context<Self>) {
        // Record trace
        let ts = cx.time();
        let receive_trace = TraceRecord {
            ts_secs: ts.as_secs(),
            ts_nsecs: ts.subsec_nanos(),
            direction: Direction::Provider,
            client_id: message.from_id,
            from_id: message.from_id,
            from_message_counter: message.from_message_counter,
            provider_message_counter: self.message_counter,
            chat_id: message.chat_id,
            chat_message_counter: message.chat_message_counter,
            size_bytes: message.size_bytes,
        };
        self.trace_out.send(receive_trace).await;

        // Hold message for some sojourn time
        for &client_id in message.to_id.iter() {
            let sojourn = self.sojourn_distribution.sample(&mut self.rng);
            cx.schedule_event(
                Duration::from_secs_f64(sojourn).max(Duration::from_nanos(1)),
                schedulable!(Provider::<D, R>::deliver),
                ProviderToClientMessage {
                    to_id: client_id,
                    from_id: message.from_id,
                    from_message_counter: message.from_message_counter,
                    provider_message_counter: self.message_counter,
                    chat_id: message.chat_id,
                    chat_message_counter: message.chat_message_counter,
                    size_bytes: message.size_bytes,
                },
            )
            .unwrap();
        }
        self.message_counter += 1;
    }

    #[nexosim(schedulable)]
    pub async fn deliver(&mut self, message: ProviderToClientMessage, cx: &Context<Self>) {
        // Record trace
        let ts = cx.time();
        let deliver_trace = TraceRecord {
            ts_secs: ts.as_secs(),
            ts_nsecs: ts.subsec_nanos(),
            direction: Direction::Client,
            client_id: message.to_id,
            from_id: message.from_id,
            from_message_counter: message.from_message_counter,
            provider_message_counter: message.provider_message_counter,
            chat_id: message.chat_id,
            chat_message_counter: message.chat_message_counter,
            size_bytes: message.size_bytes,
        };
        self.trace_out.send(deliver_trace).await;

        // Forward message
        if let Some(output) = self.push_outs.get_mut(message.to_id) {
            output.send(message.clone()).await;
        }
    }
}
