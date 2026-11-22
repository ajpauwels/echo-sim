use rand::Rng;
use rand_distr::Exp1;
use serde::{Deserialize, Serialize};

use crate::{affine::Affine, exp::Exp, mixture::Mixture, truncated::Truncated};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Distribution {
    #[default]
    Exp1,
    Exp(Exp),
    Affine(Affine),
    Truncated(Truncated),
    Mixture(Mixture),
}

impl rand_distr::Distribution<f64> for Distribution {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> f64 {
        match self {
            Distribution::Exp1 => Exp1.sample(rng),
            Distribution::Exp(d) => d.sample(rng),
            Distribution::Affine(d) => d.sample(rng),
            Distribution::Truncated(d) => d.sample(rng),
            Distribution::Mixture(d) => d.sample(rng),
        }
    }
}
