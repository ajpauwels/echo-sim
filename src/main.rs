use chat::Chat;
use client::Client;
use nexosim::{
    ports::Output,
    simulation::{Mailbox, SimInit, SimulationError},
    time::MonotonicTime,
};
use provider::Provider;
use rand::{SeedableRng, rngs::Xoshiro256PlusPlus};
use trace_file::TraceFile;

mod chat;
mod client;
mod composition;
mod config;
mod distribution;
mod message;
mod participation;
mod provider;
mod trace_file;
mod trace_record;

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
    let provider_rng = Xoshiro256PlusPlus::from_rng(&mut master_rng);

    // Make the provider
    let mut provider = Provider::new(config.provider.sojourn_distribution, provider_rng);
    let provider_mbox = Mailbox::new();

    // Add the trace sink
    let trace_file = TraceFile::create("trace.bin").unwrap();
    provider.trace_out.connect_sink(trace_file.clone());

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
                        .participation_distribution
                        .for_size(participants.len())
                        .unwrap(),
                    Xoshiro256PlusPlus::from_rng(&mut message_generation_rng),
                )
                .unwrap(),
                Mailbox::new(),
            )
        })
        .collect::<Vec<(_, _)>>();

    // Assemble the simulation, single-thread is faster than
    // multi-threaded since we're not fanning messages out
    let mut bench = SimInit::with_num_threads(1);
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

    // Run the simulation to some specified time
    simulation.step_until(config.duration)?;

    // Flush all remaining data to the trace file
    trace_file.flush().unwrap();

    Ok(())
}
