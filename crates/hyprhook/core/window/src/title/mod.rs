use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct WindowTitle {
    text: String,
}

impl Layer for WindowTitle {
    type Layer = DomainLayer;
}

impl ValueObject for WindowTitle {}

impl WindowTitle {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for WindowTitle {
    fn from(text: String) -> Self {
        Self { text }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_title_yields_its_text() {
        let text = String::from("Counter-Strike 2");

        let window_title = WindowTitle::from(text);

        assert_eq!(window_title.text(), "Counter-Strike 2");
    }
}
