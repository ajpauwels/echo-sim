use std::time::Duration;

use chat::Chat;
use client::Client;
use nexosim::{
    ports::Output,
    simulation::{Mailbox, SimInit, SimulationError},
    time::MonotonicTime,
};
use provider::Provider;
use rand::{SeedableRng, rngs::Xoshiro256PlusPlus};

mod affine;
mod chat;
mod client;
mod composition;
mod config;
mod distribution;
mod exp;
mod message;
mod mixture;
mod participation;
mod provider;
mod truncated;

fn main() -> Result<(), SimulationError> {
    // Get app config
    let config_path = "./config";
    let config_env_prefix = "APPCFG";
    let config = config::load_config(config_path, config_env_prefix).unwrap();
    let mapping = config::load_mapping(&config.mapping_file, true).unwrap();

    // Seed the master and sub-master rngs. Xoshiro256++ is a non-CS
    // PRNG as its internal 64-bit state can be trivially recovered,
    // but it is very simple, fast, and statistically robust, making
    // it an excellent simulation PRNG
    let mut master_rng = Xoshiro256PlusPlus::seed_from_u64(config.seed);
    let mut message_generation_rng = Xoshiro256PlusPlus::from_rng(&mut master_rng);

    // Make the provider
    let mut provider = Provider::default();
    let provider_mbox = Mailbox::new();

    // Identify the number of clients directly from parsing the
    // mapping file
    let num_clients = mapping.values().flatten().copied().max().unwrap() + 1;

    // Build out the clients, connecting each one bidirectionally to
    // the provider
    let clients: Vec<(Client, Mailbox<Client>)> = (0..num_clients)
        .map(|id| {
            let mut client = Client::new(id);
            let mailbox = Mailbox::new();
            client
                .message_out
                .connect(Provider::receive, &provider_mbox);
            provider.add_client(id, &mailbox);
            (client, mailbox)
        })
        .collect();

    // Build out the chats which schedule message compositions
    let chats = mapping
        .into_iter()
        .map(|(id, participants)| {
            (
                Chat::new_with_rng(
                    id,
                    participants
                        .iter()
                        .map(|&participant_idx| {
                            let (_, mailbox) = &clients[participant_idx];
                            let mut output = Output::new();
                            output.connect(Client::compose, mailbox);
                            (participant_idx, output)
                        })
                        .collect(),
                    config.message_generation.iat_distribution.clone(),
                    config
                        .message_generation
                        .participation
                        .for_size(participants.len())
                        .unwrap()
                        .clone(),
                    Xoshiro256PlusPlus::from_rng(&mut message_generation_rng),
                )
                .unwrap(),
                Mailbox::new(),
            )
        })
        .collect::<Vec<(_, _)>>();

    // let input = EventSource::new()
    //     .connect(Client::receive, &client1_mbox)
    //     .register(&mut bench);
    // let (sink, _) = event_slot(SinkState::Enabled);
    // client1.message_out.connect_sink(sink);
    let mut bench = SimInit::new();
    let t0 = MonotonicTime::EPOCH;
    bench = bench.add_model(provider, provider_mbox, "provider");
    for (client, mailbox) in clients {
        let id_string = client.id_string();
        bench = bench.add_model(client, mailbox, &id_string);
    }
    for (chat, mailbox) in chats {
        let id_string = chat.id_string();
        bench = bench.add_model(chat, mailbox, &id_string);
    }
    let mut simulation = bench.init(t0)?;
    simulation.step_until(Duration::from_secs(10))?;
    Ok(())
}
