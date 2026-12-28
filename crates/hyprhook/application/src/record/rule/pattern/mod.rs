use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use hyprhook_core_rule::window_pattern::pattern::Pattern;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum PatternRecord {
    #[default]
    Universe,
    Expression {
        text: String,
    },
}

impl Layer for PatternRecord {
    type Layer = ApplicationLayer;
}

impl From<Option<String>> for PatternRecord {
    fn from(maybe_text: Option<String>) -> Self {
        match maybe_text {
            Some(text) => Self::Expression { text },
            None => Self::Universe,
        }
    }
}

impl From<&Pattern> for PatternRecord {
    fn from(pattern: &Pattern) -> Self {
        match pattern {
            Pattern::Universe => Self::Universe,
            Pattern::Expression { text } => {
                let text = text.clone();
                Self::Expression { text }
            }
        }
    }
}

impl From<PatternRecord> for Pattern {
    fn from(pattern_record: PatternRecord) -> Self {
        match pattern_record {
            PatternRecord::Universe => Self::Universe,
            PatternRecord::Expression { text } => Self::Expression { text },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_becomes_the_pattern_it_was_made_from() {
        for maybe_text in [None, Some(String::from("^kitty$"))] {
            let pattern_record = PatternRecord::from(maybe_text);

            let pattern = Pattern::from(pattern_record.clone());

            assert_eq!(PatternRecord::from(&pattern), pattern_record);
        }
    }
}
