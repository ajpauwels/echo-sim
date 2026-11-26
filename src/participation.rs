use std::{collections::BTreeMap, fmt};

use rand::{Rng, RngExt};
use rand_distr::{Distribution, weighted::WeightedIndex};
use serde::{Deserialize, Serialize};

// The smallest chat is a dyad, so that is where the bands start
const MIN_CHAT_SIZE: usize = 2;

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct ParticipationBand {
    pub from: usize,
    pub weights: Vec<f64>,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(try_from = "Vec<ParticipationBand>", into = "Vec<ParticipationBand>")]
pub struct Participation {
    bands: BTreeMap<usize, WeightedIndex<f64>>,
}

impl Participation {
    pub fn for_size(&self, size: usize) -> Option<ChatParticipation> {
        let (_, ranks) = self.bands.range(..=size).next_back()?;
        // Every weight needs a member to go to, or a sample could
        // point past the last one
        (ranks.weights().len() <= size).then(|| ChatParticipation {
            ranks: ranks.clone(),
            size,
        })
    }
}

// Who authors the next message in a chat of `size` members, as an
// index into those members in rank order, most active first. Every
// weight but the last belongs to one member, and the last is shared
// by every member from that rank on. It can only be built through
// Participation::for_size(), which pairs the size with the band that
// applies to it
#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct ChatParticipation {
    ranks: WeightedIndex<f64>,
    size: usize,
}

impl Distribution<usize> for ChatParticipation {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> usize {
        let rank = self.ranks.sample(rng);
        let last = self.ranks.weights().len() - 1;
        if rank == last && self.size > last + 1 {
            // The last weight belongs to every member from that
            // rank on, picked uniformly
            rng.random_range(last..self.size)
        } else {
            rank
        }
    }
}

impl TryFrom<Vec<ParticipationBand>> for Participation {
    type Error = ParticipationError;

    fn try_from(value: Vec<ParticipationBand>) -> Result<Self, Self::Error> {
        let first = value.first().ok_or(ParticipationError::NoBands)?;
        if first.from != MIN_CHAT_SIZE {
            return Err(ParticipationError::FirstBand { from: first.from });
        }
        if let Some(pair) = value.windows(2).find(|pair| pair[1].from <= pair[0].from) {
            return Err(ParticipationError::NotIncreasing {
                from: pair[0].from,
                next: pair[1].from,
            });
        }
        let mut bands = BTreeMap::new();
        for ParticipationBand { from, weights } in value {
            // A band applies to chats of `from` members and more, and
            // every weight needs a member to go to
            if weights.is_empty() || weights.len() > from {
                return Err(ParticipationError::WeightCount {
                    from,
                    got: weights.len(),
                });
            }
            let index = WeightedIndex::new(weights)
                .map_err(|error| ParticipationError::Weights { from, error })?;
            bands.insert(from, index);
        }

        Ok(Self { bands })
    }
}

impl From<Participation> for Vec<ParticipationBand> {
    fn from(value: Participation) -> Self {
        value
            .bands
            .iter()
            .map(|(&from, index)| ParticipationBand {
                from,
                weights: index.weights().collect(),
            })
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParticipationError {
    NoBands,
    FirstBand {
        from: usize,
    },
    NotIncreasing {
        from: usize,
        next: usize,
    },
    WeightCount {
        from: usize,
        got: usize,
    },
    Weights {
        from: usize,
        error: rand_distr::weighted::Error,
    },
}

impl fmt::Display for ParticipationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoBands => write!(f, "participation: needs at least one band"),
            Self::FirstBand { from } => write!(
                f,
                "participation: the first band must start at chat size {MIN_CHAT_SIZE}, got {from}"
            ),
            Self::NotIncreasing { from, next } => write!(
                f,
                "participation: bands must be in strictly increasing order of `from`, got {next} after {from}"
            ),
            Self::WeightCount { from, got } => write!(
                f,
                "participation: the band from {from} needs between 1 and {from} weights, got {got}"
            ),
            Self::Weights { from, error } => write!(
                f,
                "participation: the band from {from} has invalid weights: {error}"
            ),
        }
    }
}

impl std::error::Error for ParticipationError {}
