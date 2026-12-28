use alloc::collections::BTreeSet;
use domain_driven_design_application::domain::DomainEvent;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use hyprhook_core_window::change::occasion::Occasion;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowMatch {
    occasion: Occasion,
    class_index_set: BTreeSet<usize>,
    title_index_set: BTreeSet<usize>,
}

impl Layer for WindowMatch {
    type Layer = DomainLayer;
}

impl DomainEvent for WindowMatch {}

impl WindowMatch {
    pub(crate) fn occasion(&self) -> Occasion {
        self.occasion
    }

    pub(crate) fn compute_rule_indexes(&self) -> impl Iterator<Item = usize> {
        self.class_index_set
            .intersection(&self.title_index_set)
            .copied()
    }
}

impl From<(Occasion, BTreeSet<usize>, BTreeSet<usize>)> for WindowMatch {
    fn from(
        (occasion, class_index_set, title_index_set): (Occasion, BTreeSet<usize>, BTreeSet<usize>),
    ) -> Self {
        Self {
            occasion,
            class_index_set,
            title_index_set,
        }
    }
}
