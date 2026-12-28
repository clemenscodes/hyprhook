use crate::record::rule::RuleRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use hyprhook_core_rule::Rule;
use hyprhook_core_rule::set::RuleSet;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct RuleSetRecord {
    rule_records: Vec<RuleRecord>,
}

impl Layer for RuleSetRecord {
    type Layer = ApplicationLayer;
}

impl FromIterator<RuleRecord> for RuleSetRecord {
    fn from_iter<Sequence: IntoIterator<Item = RuleRecord>>(sequence: Sequence) -> Self {
        let rule_records = Vec::from_iter(sequence);
        Self { rule_records }
    }
}

impl From<RuleSetRecord> for RuleSet {
    fn from(rule_set_record: RuleSetRecord) -> Self {
        let RuleSetRecord { rule_records } = rule_set_record;
        rule_records.into_iter().map(Rule::from).collect()
    }
}
