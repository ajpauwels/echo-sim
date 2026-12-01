use std::{
    collections::BTreeMap,
    error::Error,
    fmt::Display,
    fs::File,
    io,
    num::{self, NonZeroUsize},
    time::Duration,
};

use config::{Config as ExternalConfig, ConfigError as ExternalConfigError};
use duration_str::deserialize_duration;
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};

use crate::{distribution::Distribution, participation::Participation};

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
pub struct ProviderConfig {
    pub sojourn_distribution: Distribution,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
pub struct MessageGeneration {
    pub participation_distribution: Participation,
    pub iat_distribution: Distribution,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
pub struct Config {
    #[serde(default)]
    pub seed: u64,
    #[serde(deserialize_with = "deserialize_duration")]
    pub duration: Duration,
    pub mapping_file: String,
    pub message_generation: MessageGeneration,
    pub provider: ProviderConfig,
}

#[derive(Debug)]
pub struct ConfigError {
    parent: ExternalConfigError,
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.parent)
    }
}

impl Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.parent)
    }
}

impl From<ExternalConfigError> for ConfigError {
    fn from(value: ExternalConfigError) -> Self {
        ConfigError { parent: value }
    }
}

pub fn load_config(path: &str, prefix: &str) -> Result<Config, ConfigError> {
    let mut config_builder = ExternalConfig::builder();
    let paths = std::fs::read_dir(path)
        .map_err(|_| ExternalConfigError::Message(format!("Could not read directory at {path}")))?
        .filter_map(|result| result.ok())
        .map(|de| de.path());
    for path in paths {
        config_builder = match path.as_path().to_str() {
            Some(s) => {
                if s.ends_with(".yaml") {
                    config_builder.add_source(config::File::with_name(s))
                } else {
                    config_builder
                }
            }
            None => config_builder,
        };
    }
    Ok(config_builder
        .add_source(config::Environment::with_prefix(prefix).separator("_"))
        .build()?
        .try_deserialize::<Config>()?)
}

pub type Mapping = BTreeMap<usize, Vec<usize>>;

#[derive(Debug)]
pub enum MappingError {
    Fs(io::Error),
    Deserialisation(serde_json::Error),
    UsizeParsing(num::ParseIntError),
}

impl Error for MappingError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Fs(error) => Some(error),
            Self::Deserialisation(error) => Some(error),
            Self::UsizeParsing(error) => Some(error),
        }
    }
}

impl Display for MappingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Fs(error) => write!(f, "file: could not open mapping, {error}"),
            Self::Deserialisation(error) => {
                write!(f, "deserialisation: could not deserialise mapping, {error}")
            }
            Self::UsizeParsing(error) => {
                write!(
                    f,
                    "usize parsing: could not convert id string to usize, {error}"
                )
            }
        }
    }
}

impl From<io::Error> for MappingError {
    fn from(value: io::Error) -> Self {
        Self::Fs(value)
    }
}

impl From<serde_json::Error> for MappingError {
    fn from(value: serde_json::Error) -> Self {
        Self::Deserialisation(value)
    }
}

impl From<num::ParseIntError> for MappingError {
    fn from(value: num::ParseIntError) -> Self {
        Self::UsizeParsing(value)
    }
}

pub fn load_mapping(path: &str, zero_index: bool) -> Result<Mapping, MappingError> {
    let offset = if zero_index { 1 } else { 0 };
    let raw: BTreeMap<String, Vec<String>> =
        serde_json::from_reader(GzDecoder::new(File::open(path)?))?;
    raw.into_iter()
        .map(|(id_string, participants)| {
            let participants = participants
                .iter()
                .map(|participant_id_string| {
                    participant_id_string
                        .parse::<NonZeroUsize>()
                        .map(|id| id.get() - offset)
                })
                .collect::<Result<_, _>>()?;
            Ok((
                id_string.parse::<NonZeroUsize>()?.get() - offset,
                participants,
            ))
        })
        .collect()
}
