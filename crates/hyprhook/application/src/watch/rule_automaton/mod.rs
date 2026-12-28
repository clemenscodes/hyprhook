use crate::expression_compiler::expression_set::ExpressionSet;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::policy::Policy;
use hyprhook_core_rule::invocations::Invocations;
use hyprhook_core_rule::set::RuleSet;
use hyprhook_core_rule::set::window_match::WindowMatch;
use hyprhook_core_window::change::WindowChange;
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) struct RuleAutomaton<ExpressionSetType> {
    rule_set: RuleSet,
    class_expressions: ExpressionSetType,
    title_expressions: ExpressionSetType,
}

impl<ExpressionSetType> Layer for RuleAutomaton<ExpressionSetType> {
    type Layer = ApplicationLayer;
}

impl<ExpressionSetType> From<(RuleSet, ExpressionSetType, ExpressionSetType)>
    for RuleAutomaton<ExpressionSetType>
{
    fn from(
        (rule_set, class_expressions, title_expressions): (
            RuleSet,
            ExpressionSetType,
            ExpressionSetType,
        ),
    ) -> Self {
        Self {
            rule_set,
            class_expressions,
            title_expressions,
        }
    }
}

impl<ExpressionSetType> RuleAutomaton<ExpressionSetType> {
    pub(super) fn rule_set(&self) -> &RuleSet {
        &self.rule_set
    }
}

impl<ExpressionSetType: ExpressionSet> RuleAutomaton<ExpressionSetType> {
    pub(super) fn select_invocations(&self, window_change: &WindowChange) -> Invocations {
        let window = window_change.window();
        let class_match = self
            .class_expressions
            .match_text(window.window_class().text());
        let title_match = self
            .title_expressions
            .match_text(window.window_title().text());
        let class_index_set = BTreeSet::from(class_match);
        let title_index_set = BTreeSet::from(title_match);
        let occasion = window_change.occasion();
        let window_match = WindowMatch::from((occasion, class_index_set, title_index_set));
        self.rule_set.compute_reaction(&window_match)
    }
}
