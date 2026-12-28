use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use hyprhook_application::expression_compiler::expression_set::ExpressionSet as ExpressionSetPort;
use hyprhook_application::expression_compiler::expression_set::index_set::IndexSet;
use regex::RegexSet;

#[derive(Clone, Debug)]
pub struct ExpressionSet {
    automaton: RegexSet,
}

impl Layer for ExpressionSet {
    type Layer = InfrastructureLayer;
}

impl Adapter for ExpressionSet {}

impl Port for ExpressionSet {}

impl DrivenPort for ExpressionSet {}

impl From<RegexSet> for ExpressionSet {
    fn from(automaton: RegexSet) -> Self {
        Self { automaton }
    }
}

impl ExpressionSetPort for ExpressionSet {
    fn match_text(&self, text: &str) -> IndexSet {
        self.automaton.matches(text).into_iter().collect()
    }
}
