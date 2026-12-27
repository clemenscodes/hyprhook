use domain_driven_design_core::layer::{DomainLayer, Layer};
use std::error::Error;
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum RuleSetError {
    ClassPattern { error: regex::Error },
    TitlePattern { error: regex::Error },
}

impl Layer for RuleSetError {
    type Layer = DomainLayer;
}

impl fmt::Display for RuleSetError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ClassPattern { error } => {
                write!(formatter, "the class of a rule is no valid regex: {error}")
            }
            Self::TitlePattern { error } => {
                write!(formatter, "the title of a rule is no valid regex: {error}")
            }
        }
    }
}

impl Error for RuleSetError {}
