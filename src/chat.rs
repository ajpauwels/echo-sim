use std::{collections::BTreeMap, fmt, time::Duration};

use nexosim::{
    model::{Context, Model, schedulable},
    ports::Output,
    simulation::Address,
};
use rand::Rng;
use rand_distr::{Distribution, weighted::WeightedIndex};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{client::Client, composition::Composition};

#[derive(Serialize, Deserialize)]
pub struct Chat<D, R> {
    pub composition_outs: BTreeMap<String, Output<Composition>>,
    pub iat_distribution: D,
    pub participation: WeightedIndex<f64>,
    rng: R,
}

/// UNCOMMENT IF YOU WANT TO INITIALISE WITHOUT CUSTOM RNG
// impl<D> Chat<D, Xoshiro256PlusPlus>
// where
//     D: Distribution<f64> + Send + Serialize + DeserializeOwned + 'static,
// {
//     pub fn new(iat_distribution: D) -> Self {
//         Self::new_with_rng(iat_distribution, rand::make_rng())
//     }
// }

#[Model]
impl<D, R> Chat<D, R>
where
    D: Distribution<f64> + Send + Serialize + DeserializeOwned + 'static,
    R: Rng + Send + Serialize + DeserializeOwned + 'static,
{
    pub fn new_with_rng(
        iat_distribution: D,
        participation_weights: Vec<f64>,
        rng: R,
    ) -> Result<Self, ChatError> {
        Ok(Chat {
            composition_outs: BTreeMap::default(),
            iat_distribution,
            participation: WeightedIndex::new(participation_weights)?,
            rng,
        })
    }

    pub fn add_client(&mut self, id: &str, address: impl Into<Address<Client>>) {
        let mut output = Output::new();
        output.connect(Client::send, address);
        self.composition_outs.insert(id.to_owned(), output);
    }

    #[nexosim(init)]
    async fn init(&mut self, cx: &Context<Self>) {
        let iat = self.iat_distribution.sample(&mut self.rng);
        cx.schedule_event(
            // Clamp to 1 nanosecond if we get 0-samples and it
            // creates problems
            // Duration::from_secs_f64(iat).max(Duration::from_nanos(1)),
            Duration::from_secs_f64(iat),
            schedulable!(Chat::<D, R>::compose),
            (),
        )
        .unwrap()
    }

    #[nexosim(schedulable)]
    async fn compose(&mut self, _: ()) {
        // if let Some(output) = self.composition_outs.get_mut(&author) {
        //     output.send(Composition::new()).await;
        // }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ChatError {
    ParticipationWeights(rand::distr::weighted::Error),
}

impl fmt::Display for ChatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChatError::ParticipationWeights(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for ChatError {}

impl From<rand::distr::weighted::Error> for ChatError {
    fn from(value: rand::distr::weighted::Error) -> Self {
        Self::ParticipationWeights(value)
    }
}
