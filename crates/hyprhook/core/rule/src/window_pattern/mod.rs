pub mod pattern;

use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use pattern::Pattern;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct WindowPattern {
    class_pattern: Pattern,
    title_pattern: Pattern,
}

impl Layer for WindowPattern {
    type Layer = DomainLayer;
}

impl ValueObject for WindowPattern {}

impl WindowPattern {
    pub(crate) fn class_pattern(&self) -> &Pattern {
        &self.class_pattern
    }

    pub(crate) fn title_pattern(&self) -> &Pattern {
        &self.title_pattern
    }
}

impl From<(Pattern, Pattern)> for WindowPattern {
    fn from((class_pattern, title_pattern): (Pattern, Pattern)) -> Self {
        Self {
            class_pattern,
            title_pattern,
        }
    }
}
