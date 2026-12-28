use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::error::Error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WatchError<RuleSourceError, ExpressionError, CompositorError> {
    RuleSource {
        error: RuleSourceError,
    },
    ClassExpression {
        source_text: String,
        error: ExpressionError,
    },
    TitleExpression {
        source_text: String,
        error: ExpressionError,
    },
    Compositor {
        error: CompositorError,
    },
}

impl<RuleSourceError, ExpressionError, CompositorError> Layer
    for WatchError<RuleSourceError, ExpressionError, CompositorError>
{
    type Layer = ApplicationLayer;
}

impl<RuleSourceError, ExpressionError, CompositorError> fmt::Display
    for WatchError<RuleSourceError, ExpressionError, CompositorError>
where
    RuleSourceError: fmt::Display,
    ExpressionError: fmt::Display,
    CompositorError: fmt::Display,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RuleSource { error } => write!(formatter, "the rules are not usable: {error}"),
            Self::ClassExpression { source_text, error } => {
                write!(
                    formatter,
                    "the rules are not usable: invalid regex in config {source_text}: the class of a rule is no valid regex: {error}"
                )
            }
            Self::TitleExpression { source_text, error } => {
                write!(
                    formatter,
                    "the rules are not usable: invalid regex in config {source_text}: the title of a rule is no valid regex: {error}"
                )
            }
            Self::Compositor { error } => {
                write!(formatter, "the compositor is not reachable: {error}")
            }
        }
    }
}

impl<RuleSourceError, ExpressionError, CompositorError> Error
    for WatchError<RuleSourceError, ExpressionError, CompositorError>
where
    RuleSourceError: fmt::Debug + fmt::Display,
    ExpressionError: fmt::Debug + fmt::Display,
    CompositorError: fmt::Debug + fmt::Display,
{
}
