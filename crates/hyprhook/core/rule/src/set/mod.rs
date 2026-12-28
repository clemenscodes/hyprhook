pub mod window_match;

use crate::Rule;
use crate::invocations::Invocations;
use crate::set::window_match::WindowMatch;
use crate::window_pattern::WindowPattern;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::policy::Policy;
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct RuleSet {
    rules: Vec<Rule>,
}

impl Layer for RuleSet {
    type Layer = DomainLayer;
}

impl ValueObject for RuleSet {}

impl RuleSet {
    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    pub fn universal_rule_count(&self) -> usize {
        let window_pattern = WindowPattern::default();
        self.window_patterns()
            .filter(|rule_pattern| **rule_pattern == window_pattern)
            .count()
    }

    pub fn window_patterns(&self) -> impl Iterator<Item = &WindowPattern> {
        self.rules.iter().map(Rule::window_pattern)
    }
}

impl FromIterator<Rule> for RuleSet {
    fn from_iter<Sequence: IntoIterator<Item = Rule>>(sequence: Sequence) -> Self {
        let rules = Vec::from_iter(sequence);
        Self { rules }
    }
}

impl Policy<WindowMatch> for RuleSet {
    type Reaction = Invocations;

    fn compute_reaction(&self, window_match: &WindowMatch) -> Self::Reaction {
        let occasion = window_match.occasion();
        window_match
            .compute_rule_indexes()
            .filter_map(|rule_index| self.rules.get(rule_index))
            .filter_map(|rule| rule.hooks().maybe_invocation(occasion))
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hooks::Hooks;
    use crate::hooks::hook::Hook;
    use crate::window_pattern::pattern::Pattern;
    use alloc::collections::BTreeSet;
    use alloc::string::String;
    use hyprhook_core_invocation::tests::fixture::invocation_factory;
    use hyprhook_core_window::change::occasion::Occasion;

    mod helper {
        use super::*;

        pub(super) fn rule_factory(class_expression: Option<&str>, hooks: &[Hook]) -> Rule {
            let class_pattern = Pattern::from(class_expression.map(String::from));
            let window_pattern = WindowPattern::from((class_pattern, Pattern::Universe));
            let hooks = Hooks::from_iter(hooks.iter().cloned());
            Rule::from((window_pattern, hooks))
        }
    }

    #[test]
    fn a_reaction_contains_the_invocation_for_the_occasion_from_every_matching_rule_in_order() {
        let invocations = ["start-recording", "dispatch", "stop-recording"]
            .map(|argument| invocation_factory("hyprctl", &[argument]));
        let [first_hook, title_hook, last_hook] = [
            (Occasion::Creation, invocations[0].clone()),
            (Occasion::Creation, invocations[1].clone()),
            (Occasion::Closure, invocations[2].clone()),
        ]
        .map(|hook| [Hook::from(hook)]);
        let rule_set = RuleSet::from_iter([
            helper::rule_factory(None, &first_hook),
            helper::rule_factory(None, &first_hook),
            helper::rule_factory(None, &last_hook),
            helper::rule_factory(None, &title_hook),
        ]);
        let class_index_set = BTreeSet::from([0, 2, 3]);
        let title_index_set = BTreeSet::from([0, 1, 2, 3]);
        let window_match = WindowMatch::from((
            Occasion::Creation,
            class_index_set,
            title_index_set,
        ));

        let reaction = rule_set.compute_reaction(&window_match);

        let expectation = Invocations::from_iter(invocations[..2].iter().cloned());
        assert_eq!(reaction, expectation);
    }

    #[test]
    fn a_rule_reacts_only_where_its_class_and_its_title_match() {
        let hook = Hook::from((Occasion::Creation, invocation_factory("hyprctl", &[])));
        let rule_set = RuleSet::from_iter([helper::rule_factory(None, &[hook])]);
        let rule_index_set = BTreeSet::from([0]);
        let window_matches = [
            (rule_index_set.clone(), rule_index_set.clone(), 1),
            (rule_index_set.clone(), BTreeSet::new(), 0),
            (BTreeSet::new(), rule_index_set, 0),
            (BTreeSet::new(), BTreeSet::new(), 0),
        ];

        for (class_index_set, title_index_set, invocation_count) in window_matches {
            let window_match = WindowMatch::from((
                Occasion::Creation,
                class_index_set,
                title_index_set,
            ));

            let reaction = rule_set.compute_reaction(&window_match);

            assert_eq!(reaction.into_iter().count(), invocation_count);
        }
    }

    #[test]
    fn a_rule_set_counts_its_rules_and_the_universal_ones_among_them() {
        let rule_set = RuleSet::from_iter([
            helper::rule_factory(Some("^kitty$"), &[]),
            helper::rule_factory(None, &[]),
        ]);

        assert_eq!(rule_set.rule_count(), 2);
        assert_eq!(rule_set.universal_rule_count(), 1);
    }

    #[test]
    fn a_rule_set_without_rules_has_no_reaction() {
        let rule_set = RuleSet::default();
        let rule_index_set = BTreeSet::from([0]);
        let window_match = WindowMatch::from((
            Occasion::Creation,
            rule_index_set.clone(),
            rule_index_set,
        ));

        let invocations = rule_set.compute_reaction(&window_match);

        assert_eq!(rule_set.rule_count(), 0);
        assert_eq!(invocations, Invocations::default());
    }
}
