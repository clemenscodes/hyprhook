use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum Pattern {
    #[default]
    Universe,
    Expression {
        text: String,
    },
}

impl Layer for Pattern {
    type Layer = DomainLayer;
}

impl ValueObject for Pattern {}

impl Pattern {
    const UNIVERSAL_EXPRESSION: &str = "(?s:.*)";

    pub(crate) fn expression(&self) -> &str {
        match self {
            Self::Universe => Self::UNIVERSAL_EXPRESSION,
            Self::Expression { text } => text,
        }
    }
}

impl From<Option<String>> for Pattern {
    fn from(maybe_text: Option<String>) -> Self {
        match maybe_text {
            Some(text) => Self::Expression { text },
            None => Self::Universe,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_with_a_text_has_that_expression() {
        let maybe_text = Some(String::from("^gamescope$"));

        let pattern = Pattern::from(maybe_text);

        assert_eq!(pattern.expression(), "^gamescope$");
    }

    #[test]
    fn a_pattern_without_a_text_is_the_universe() {
        let pattern = Pattern::from(None);

        assert_eq!(pattern, Pattern::Universe);
        assert_eq!(pattern.expression(), "(?s:.*)");
    }
}
