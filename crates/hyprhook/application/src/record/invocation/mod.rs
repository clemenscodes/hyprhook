use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use hyprhook_core_invocation::Invocation;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InvocationRecord {
    program: String,
    arguments: Vec<String>,
}

impl Layer for InvocationRecord {
    type Layer = ApplicationLayer;
}

impl InvocationRecord {
    pub fn program(&self) -> &str {
        &self.program
    }

    pub fn arguments(&self) -> &[String] {
        &self.arguments
    }
}

impl From<(String, Vec<String>)> for InvocationRecord {
    fn from((program, arguments): (String, Vec<String>)) -> Self {
        Self { program, arguments }
    }
}

impl From<&Invocation> for InvocationRecord {
    fn from(invocation: &Invocation) -> Self {
        let program = String::from(invocation.program());
        let arguments = invocation.arguments().to_vec();
        Self { program, arguments }
    }
}

impl From<InvocationRecord> for Invocation {
    fn from(invocation_record: InvocationRecord) -> Self {
        let InvocationRecord { program, arguments } = invocation_record;
        Self::from((program, arguments))
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;

    pub mod fixture {
        use crate::record::invocation::InvocationRecord;

        pub fn invocation_record_factory(program: &str, arguments: &[&str]) -> InvocationRecord {
            let program = String::from(program);
            let arguments = Vec::from_iter(arguments.iter().copied().map(String::from));
            InvocationRecord::from((program, arguments))
        }
    }

    #[test]
    fn a_record_becomes_the_invocation_it_was_made_from() {
        let invocation_record = fixture::invocation_record_factory("hyprctl", &["dispatch"]);

        let invocation = Invocation::from(invocation_record.clone());

        assert_eq!(InvocationRecord::from(&invocation), invocation_record);
        assert_eq!(invocation_record.program(), "hyprctl");
        assert_eq!(invocation_record.arguments(), ["dispatch"]);
    }
}
