use std::fmt;

use rand::Rng;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

use crate::distribution::Distribution;

// Since the sample logic re-samples from the inner distribution until
// the sample is in-bounds, it's possible for poorly defined bounds to
// reject all or the vast majority of samples and to infinitely draw;
// this caps the number of draws and forces a panic, immediately
// surfacing the error to the developer
const MAX_ATTEMPTS: usize = 1_000_000;

// Rejection-samples the inner distribution until min < x <= max; a
// missing bound is unbounded on that side. The lower bound is
// exclusive and the upper inclusive so that adjacent truncated
// components partition the line
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, remote = "Self")]
pub struct Truncated {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    max: Option<f64>,
    distribution: Box<Distribution>,
}

impl Truncated {
    pub fn new(
        min: Option<f64>,
        max: Option<f64>,
        distribution: Distribution,
    ) -> Result<Self, TruncatedError> {
        if let Some(bound) = [min, max].into_iter().flatten().find(|b| !b.is_finite()) {
            return Err(TruncatedError::InvalidBound(bound));
        }
        if let (Some(min), Some(max)) = (min, max)
            && min >= max
        {
            return Err(TruncatedError::EmptyRange { min, max });
        }
        Ok(Self {
            min,
            max,
            distribution: Box::new(distribution),
        })
    }

    fn contains(&self, x: f64) -> bool {
        self.min.is_none_or(|min| x > min) && self.max.is_none_or(|max| x <= max)
    }
}

impl rand_distr::Distribution<f64> for Truncated {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> f64 {
        for _ in 0..MAX_ATTEMPTS {
            let x = self.distribution.sample(rng);
            if self.contains(x) {
                return x;
            }
        }
        panic!("truncation range has negligible probability mass under the inner distribution");
    }
}

// The "remote" tag above makes the derives generate inherent
// serialize()/deserialize() functions instead of the trait impls, so
// that deserialisation can go through new()
impl<'de> Deserialize<'de> for Truncated {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let Truncated {
            min,
            max,
            distribution,
        } = Truncated::deserialize(deserializer)?;
        Truncated::new(min, max, *distribution).map_err(de::Error::custom)
    }
}

impl Serialize for Truncated {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Truncated::serialize(self, serializer)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TruncatedError {
    InvalidBound(f64),
    EmptyRange { min: f64, max: f64 },
}

impl fmt::Display for TruncatedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBound(x) => write!(f, "truncated: bounds must be finite, got {x}"),
            Self::EmptyRange { min, max } => {
                write!(f, "truncated: no value satisfies {min} < x <= {max}")
            }
        }
    }
}

impl std::error::Error for TruncatedError {}
