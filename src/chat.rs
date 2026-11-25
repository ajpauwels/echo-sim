use std::{fmt, time::Duration};

use nexosim::{
    model::{Context, Model, schedulable},
    ports::Output,
};
use rand::{Rng, seq::SliceRandom};
use rand_distr::Distribution;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::composition::Composition;

#[derive(Serialize, Deserialize)]
pub struct Chat<D1, D2, R> {
    id: usize,
    id_string: String,
    pub participants: Vec<(usize, Output<Composition>)>,
    pub iat_distribution: D1,
    pub participation_distribution: D2,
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
impl<D1, D2, R> Chat<D1, D2, R>
where
    D1: Distribution<f64> + Send + Serialize + DeserializeOwned + 'static,
    D2: Distribution<usize> + Send + Serialize + DeserializeOwned + 'static,
    R: Rng + Send + Serialize + DeserializeOwned + 'static,
{
    pub fn new_with_rng(
        id: usize,
        mut participants: Vec<(usize, Output<Composition>)>,
        iat_distribution: D1,
        participation_distribution: D2,
        mut rng: R,
    ) -> Result<Self, ChatError> {
        participants.shuffle(&mut rng);
        Ok(Chat {
            id,
            id_string: format!("chat_{id}"),
            participants,
            iat_distribution,
            participation_distribution,
            rng,
        })
    }

    // pub fn add_client(&mut self, id: &str, address: impl Into<Address<Client>>) {
    //     let mut output = Output::new();
    //     output.connect(Client::send, address);
    //     self.composition_outs.insert(id.to_owned(), output);
    // }

    #[nexosim(init)]
    async fn init(&mut self, cx: &Context<Self>) {
        let iat = self.iat_distribution.sample(&mut self.rng);
        cx.schedule_event(
            // Clamp to 1 nanosecond if we get 0-samples and it
            // creates problems
            // Duration::from_secs_f64(iat).max(Duration::from_nanos(1)),
            Duration::from_secs_f64(iat),
            schedulable!(Chat::<D1, D2, R>::compose),
            (),
        )
        .unwrap()
    }

    #[nexosim(schedulable)]
    async fn compose(&mut self, _: ()) {
        let idx = self.participation_distribution.sample(&mut self.rng);
        // if let Some(output) = self.composition_outs.get_mut(&author) {
        //     output.send(Composition::new()).await;
        // }
    }

    pub fn id(&self) -> usize {
        self.id
    }

    pub fn id_string(&self) -> String {
        format!("chat_{}", self.id)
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
