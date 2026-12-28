use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct WindowClass {
    text: String,
}

impl Layer for WindowClass {
    type Layer = DomainLayer;
}

impl ValueObject for WindowClass {}

impl WindowClass {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for WindowClass {
    fn from(text: String) -> Self {
        Self { text }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_class_yields_its_text() {
        let text = String::from("gamescope");

        let window_class = WindowClass::from(text);

        assert_eq!(window_class.text(), "gamescope");
    }
}
