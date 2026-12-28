mod rule_table;

use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use hyprhook_application::record::rule::RuleRecord;
use hyprhook_application::record::rule::set::RuleSetRecord;
use rule_table::RuleTable;
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Deserialize)]
pub(crate) struct Document {
    #[serde(default, rename = "rule")]
    rule_tables: Vec<RuleTable>,
}

impl Layer for Document {
    type Layer = InfrastructureLayer;
}

impl From<Document> for RuleSetRecord {
    fn from(document: Document) -> Self {
        let Document { rule_tables } = document;
        rule_tables.into_iter().map(RuleRecord::from).collect()
    }
}
