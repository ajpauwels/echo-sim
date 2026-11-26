use std::fmt;

use rand::Rng;
use rand_distr::weighted::WeightedIndex;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

use crate::distribution::Distribution;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, remote = "Self")]
pub struct Mixture {
    components: Vec<Weighted>,
    #[serde(skip, default = "placeholder_index")]
    index: WeightedIndex<f64>,
}

fn placeholder_index() -> WeightedIndex<f64> {
    WeightedIndex::new([1.0]).expect("a single positive weight is always valid")
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Weighted {
    pub weight: f64,
    pub distribution: Distribution,
}

impl Mixture {
    pub fn new(components: Vec<Weighted>) -> Result<Self, MixtureError> {
        if components.is_empty() {
            return Err(MixtureError::NoComponents);
        }
        let mut total = 0.0;
        for component in &components {
            if !(component.weight.is_finite() && component.weight >= 0.0) {
                return Err(MixtureError::InvalidWeight(component.weight));
            }
            total += component.weight;
        }
        if total <= 0.0 {
            return Err(MixtureError::ZeroTotalWeight);
        }
        let index = WeightedIndex::new(components.iter().map(|c| c.weight))
            .map_err(MixtureError::Weights)?;
        Ok(Self { components, index })
    }
}

impl rand_distr::Distribution<f64> for Mixture {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> f64 {
        self.components[self.index.sample(rng)]
            .distribution
            .sample(rng)
    }
}

impl<'de> Deserialize<'de> for Mixture {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let Mixture { components, .. } = Mixture::deserialize(deserializer)?;
        Mixture::new(components).map_err(de::Error::custom)
    }
}

impl Serialize for Mixture {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Mixture::serialize(self, serializer)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MixtureError {
    NoComponents,
    InvalidWeight(f64),
    ZeroTotalWeight,
    Weights(rand_distr::weighted::Error),
}

impl fmt::Display for MixtureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoComponents => write!(f, "mixture: needs at least one component"),
            Self::InvalidWeight(x) => {
                write!(f, "mixture: weights must be finite and >= 0, got {x}")
            }
            Self::ZeroTotalWeight => write!(f, "mixture: weights sum to zero"),
            Self::Weights(e) => write!(f, "mixture: {e}"),
        }
    }
}

impl std::error::Error for MixtureError {}
