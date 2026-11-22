use std::fmt;

use rand::Rng;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

use crate::distribution::Distribution;

// scale * x + offset, or scale * (x + offset) when scale_offset is
// set, i.e. the offset is then written in the inner distribution's
// units
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, remote = "Self")]
pub struct Affine {
    #[serde(default = "one", skip_serializing_if = "is_one")]
    scale: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    offset: f64,
    #[serde(default, skip_serializing_if = "is_false")]
    scale_offset: bool,
    distribution: Box<Distribution>,
}

fn one() -> f64 {
    1.0
}

fn is_one(x: &f64) -> bool {
    *x == 1.0
}

fn is_zero(x: &f64) -> bool {
    *x == 0.0
}

fn is_false(b: &bool) -> bool {
    !*b
}

impl Affine {
    pub fn new(
        scale: f64,
        offset: f64,
        scale_offset: bool,
        distribution: Distribution,
    ) -> Result<Self, AffineError> {
        if !scale.is_finite() {
            return Err(AffineError::InvalidScale(scale));
        }
        if !offset.is_finite() {
            return Err(AffineError::InvalidOffset(offset));
        }
        Ok(Self {
            scale,
            offset,
            scale_offset,
            distribution: Box::new(distribution),
        })
    }
}

impl rand_distr::Distribution<f64> for Affine {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> f64 {
        let x = self.distribution.sample(rng);
        if self.scale_offset {
            (x + self.offset) * self.scale
        } else {
            x * self.scale + self.offset
        }
    }
}

impl<'de> Deserialize<'de> for Affine {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let Affine {
            scale,
            offset,
            scale_offset,
            distribution,
        } = Affine::deserialize(deserializer)?;
        Affine::new(scale, offset, scale_offset, *distribution).map_err(de::Error::custom)
    }
}

impl Serialize for Affine {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Affine::serialize(self, serializer)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum AffineError {
    InvalidScale(f64),
    InvalidOffset(f64),
}

impl fmt::Display for AffineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidScale(x) => write!(f, "affine: scale must be finite, got {x}"),
            Self::InvalidOffset(x) => write!(f, "affine: offset must be finite, got {x}"),
        }
    }
}

impl std::error::Error for AffineError {}
