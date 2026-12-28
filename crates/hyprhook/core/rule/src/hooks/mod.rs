pub mod hook;

use alloc::collections::BTreeMap;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use hook::Hook;
use hyprhook_core_invocation::Invocation;
use hyprhook_core_window::change::occasion::Occasion;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Hooks {
    invocations: BTreeMap<Occasion, Invocation>,
}

impl Layer for Hooks {
    type Layer = DomainLayer;
}

impl ValueObject for Hooks {}

impl Hooks {
    pub fn maybe_invocation(&self, occasion: Occasion) -> Option<&Invocation> {
        self.invocations.get(&occasion)
    }
}

impl FromIterator<Hook> for Hooks {
    fn from_iter<Sequence: IntoIterator<Item = Hook>>(sequence: Sequence) -> Self {
        let mut invocations = BTreeMap::new();
        for hook in sequence {
            let occasion = hook.occasion();
            let invocation = hook.invocation().clone();
            invocations.insert(occasion, invocation);
        }
        Self { invocations }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hyprhook_core_invocation::tests::fixture::invocation_factory;

    #[test]
    fn hooks_yield_the_invocation_for_its_occasion_alone() {
        let invocation = invocation_factory("obs-cli", &["start-recording"]);
        let hook = Hook::from((Occasion::Creation, invocation.clone()));

        let hooks = Hooks::from_iter([hook]);

        assert_eq!(
            hooks.maybe_invocation(Occasion::Creation),
            Some(&invocation)
        );
        assert_eq!(hooks.maybe_invocation(Occasion::Closure), None);
        assert_eq!(hooks.maybe_invocation(Occasion::FocusGain), None);
        assert_eq!(hooks.maybe_invocation(Occasion::FocusLoss), None);
    }
}
