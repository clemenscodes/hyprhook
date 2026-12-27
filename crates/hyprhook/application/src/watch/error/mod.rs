use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use std::error::Error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WatchError<RuleSourceError, CompositorError> {
    RuleSource { error: RuleSourceError },
    Compositor { error: CompositorError },
}

impl<RuleSourceError, CompositorError> Layer for WatchError<RuleSourceError, CompositorError> {
    type Layer = ApplicationLayer;
}

impl<RuleSourceError: fmt::Display, CompositorError: fmt::Display> fmt::Display
    for WatchError<RuleSourceError, CompositorError>
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RuleSource { error } => write!(formatter, "the rules are not usable: {error}"),
            Self::Compositor { error } => {
                write!(formatter, "the compositor is not reachable: {error}")
            }
        }
    }
}

impl<RuleSourceError, CompositorError> Error for WatchError<RuleSourceError, CompositorError>
where
    RuleSourceError: fmt::Debug + fmt::Display,
    CompositorError: fmt::Debug + fmt::Display,
{
}
