use std::fmt;

use rand::Rng;
use rand_distr::{Distribution, Exp1};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, remote = "Self")]
pub struct Exp {
    lambda: f64,
}

impl Exp {
    pub fn new(lambda: f64) -> Result<Self, ExpError> {
        if lambda.is_finite() && lambda > 0.0 {
            Ok(Self { lambda })
        } else {
            Err(ExpError::InvalidRate(lambda))
        }
    }
}

impl Distribution<f64> for Exp {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> f64 {
        let standard: f64 = Exp1.sample(rng);
        standard / self.lambda
    }
}

// The "remote" tag above makes the derives generate inherent
// serialize()/deserialize() functions instead of the trait impls, so
// that deserialisation can go through new()
impl<'de> Deserialize<'de> for Exp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let Exp { lambda } = Exp::deserialize(deserializer)?;
        Exp::new(lambda).map_err(de::Error::custom)
    }
}

impl Serialize for Exp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Exp::serialize(self, serializer)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExpError {
    InvalidRate(f64),
}

impl fmt::Display for ExpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRate(x) => {
                write!(f, "exp: lambda must be a positive finite number, got {x}")
            }
        }
    }
}

impl std::error::Error for ExpError {}
