pub mod pattern;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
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
    pub fn class_pattern(&self) -> &Pattern {
        &self.class_pattern
    }

    pub fn title_pattern(&self) -> &Pattern {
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

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    #[test]
    fn a_window_pattern_yields_the_pattern_for_the_class_and_the_one_for_the_title() {
        let class_pattern = Pattern::from(Some(String::from("^gamescope$")));
        let title_pattern = Pattern::Universe;

        let window_pattern = WindowPattern::from((class_pattern.clone(), title_pattern.clone()));

        assert_eq!(window_pattern.class_pattern(), &class_pattern);
        assert_eq!(window_pattern.title_pattern(), &title_pattern);
    }
}
