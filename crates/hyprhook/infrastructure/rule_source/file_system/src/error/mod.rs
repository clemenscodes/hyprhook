use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use hyprhook_core_rule::set::RuleSetError;
use std::error::Error;
use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum RuleSourceError {
    File {
        path: PathBuf,
        error: io::Error,
    },
    Syntax {
        path: PathBuf,
        error: toml::de::Error,
    },
    Pattern {
        path: PathBuf,
        error: RuleSetError,
    },
}

impl Layer for RuleSourceError {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for RuleSourceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File { path, error } => {
                write!(formatter, "cannot read config {}: {error}", path.display())
            }
            Self::Syntax { path, error } => {
                write!(
                    formatter,
                    "config parse error in {}: {error}",
                    path.display()
                )
            }
            Self::Pattern { path, error } => {
                write!(
                    formatter,
                    "invalid regex in config {}: {error}",
                    path.display()
                )
            }
        }
    }
}

impl Error for RuleSourceError {}
