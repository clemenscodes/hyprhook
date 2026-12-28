use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct IndexSet {
    indexes: BTreeSet<usize>,
}

impl Layer for IndexSet {
    type Layer = ApplicationLayer;
}

impl FromIterator<usize> for IndexSet {
    fn from_iter<Sequence: IntoIterator<Item = usize>>(sequence: Sequence) -> Self {
        let indexes = BTreeSet::from_iter(sequence);
        Self { indexes }
    }
}

impl From<IndexSet> for BTreeSet<usize> {
    fn from(index_set: IndexSet) -> Self {
        let IndexSet { indexes } = index_set;
        indexes
    }
}
