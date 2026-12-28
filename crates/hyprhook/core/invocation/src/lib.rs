#![no_std]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Invocation {
    program: String,
    arguments: Vec<String>,
}

impl Layer for Invocation {
    type Layer = DomainLayer;
}

impl ValueObject for Invocation {}

impl Invocation {
    pub fn program(&self) -> &str {
        &self.program
    }

    pub fn arguments(&self) -> &[String] {
        &self.arguments
    }
}

impl From<(String, Vec<String>)> for Invocation {
    fn from((program, arguments): (String, Vec<String>)) -> Self {
        Self { program, arguments }
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;
    #[cfg(test)]
    use alloc::vec;

    pub mod fixture {
        use crate::Invocation;
        use alloc::string::String;
        use alloc::vec::Vec;

        pub fn invocation_factory(program: &str, arguments: &[&str]) -> Invocation {
            let program = String::from(program);
            let arguments = Vec::from_iter(arguments.iter().copied().map(String::from));
            Invocation::from((program, arguments))
        }
    }

    #[test]
    fn an_invocation_yields_its_program_and_its_arguments() {
        let program = String::from("hyprctl");
        let arguments = vec![String::from("dispatch"), String::from("submap")];

        let invocation = Invocation::from((program, arguments.clone()));

        assert_eq!(invocation.program(), "hyprctl");
        assert_eq!(invocation.arguments(), arguments);
        assert_eq!(
            fixture::invocation_factory("hyprctl", &["dispatch", "submap"]),
            invocation
        );
    }
}
