use alloc::string::String;
use domain_driven_design_application::identifier::Identifier;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowAddress {
    text: String,
}

impl Layer for WindowAddress {
    type Layer = DomainLayer;
}

impl ValueObject for WindowAddress {}

impl Identifier for WindowAddress {}

impl From<String> for WindowAddress {
    fn from(text: String) -> Self {
        Self { text }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_window_addresses_are_equal_by_their_text() {
        let window_addresses = ["0x1", "0x1", "0x2"]
            .map(|text| WindowAddress::from(String::from(text)));

        assert_eq!(window_addresses[0], window_addresses[1]);
        assert_ne!(window_addresses[0], window_addresses[2]);
    }
}
