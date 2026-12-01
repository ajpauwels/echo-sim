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
    message_counter: u64,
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
            message_counter: 0,
            participants,
            iat_distribution,
            participation_distribution,
            rng,
        })
    }

    #[nexosim(init)]
    async fn init(&mut self, cx: &Context<Self>) {
        let iat = self.iat_distribution.sample(&mut self.rng);
        cx.schedule_event(
            // Clamp to 1 nanosecond if we get 0-samples and it
            // creates problems
            Duration::from_secs_f64(iat).max(Duration::from_nanos(1)),
            schedulable!(Chat::<D1, D2, R>::compose),
            (),
        )
        .unwrap()
    }

    #[nexosim(schedulable)]
    async fn compose(&mut self, _: (), cx: &Context<Self>) {
        let sender_idx = self.participation_distribution.sample(&mut self.rng);
        let recipients: Vec<usize> = self
            .participants
            .iter()
            .enumerate()
            .filter_map(|(recipient_idx, (recipient_id, _))| {
                if recipient_idx != sender_idx {
                    Some(*recipient_id)
                } else {
                    None
                }
            })
            .collect();
        let (_, output) = &mut self.participants[sender_idx];
        output
            .send(Composition::new(self.id, self.message_counter, recipients))
            .await;
        self.message_counter += 1;
        let iat = self.iat_distribution.sample(&mut self.rng);
        cx.schedule_event(
            // Clamp to 1 nanosecond if we get 0-samples and it
            // creates problems
            Duration::from_secs_f64(iat).max(Duration::from_nanos(1)),
            schedulable!(Chat::<D1, D2, R>::compose),
            (),
        )
        .unwrap()
    }

    // pub fn id(&self) -> usize {
    //     self.id
    // }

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
