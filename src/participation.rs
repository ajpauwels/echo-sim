use std::{collections::BTreeMap, fmt};

use rand_distr::weighted::WeightedIndex;
use serde::{Deserialize, Serialize};

// How many of a chat's most active members have a weight of their
// own; all the members beyond them share one more weight
const RANKED_SENDERS: usize = 3;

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
    pub fn for_size(&self, size: usize) -> Option<&WeightedIndex<f64>> {
        self.bands
            .range(..=size)
            .next_back()
            .map(|(_, index)| index)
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
        for size in MIN_CHAT_SIZE + 1..=RANKED_SENDERS + 1 {
            if value.get(size - MIN_CHAT_SIZE).map(|band| band.from) != Some(size) {
                return Err(ParticipationError::MissingBand { size });
            }
        }
        let mut bands = BTreeMap::new();
        for ParticipationBand { from, weights } in value {
            let expected = from.min(RANKED_SENDERS + 1);
            if weights.len() != expected {
                return Err(ParticipationError::WeightCount {
                    from,
                    expected,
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
    MissingBand {
        size: usize,
    },
    WeightCount {
        from: usize,
        expected: usize,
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
            Self::MissingBand { size } => write!(
                f,
                "participation: chat size {size} needs a band of its own, because every size up to {} takes a different number of weights",
                RANKED_SENDERS + 1
            ),
            Self::WeightCount {
                from,
                expected,
                got,
            } => write!(
                f,
                "participation: the band from {from} needs {expected} weights, got {got}"
            ),
            Self::Weights { from, error } => write!(
                f,
                "participation: the band from {from} has invalid weights: {error}"
            ),
        }
    }
}

impl std::error::Error for ParticipationError {}
