use alloc::vec::IntoIter;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use hyprhook_core_invocation::Invocation;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Invocations {
    invocations: Vec<Invocation>,
}

impl Layer for Invocations {
    type Layer = DomainLayer;
}

impl ValueObject for Invocations {}

impl FromIterator<Invocation> for Invocations {
    fn from_iter<Sequence: IntoIterator<Item = Invocation>>(sequence: Sequence) -> Self {
        let invocations = Vec::from_iter(sequence);
        Self { invocations }
    }
}

impl IntoIterator for Invocations {
    type Item = Invocation;
    type IntoIter = IntoIter<Invocation>;

    fn into_iter(self) -> Self::IntoIter {
        self.invocations.into_iter()
    }
}
