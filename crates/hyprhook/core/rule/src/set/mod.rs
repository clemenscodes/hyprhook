mod error;

pub use error::RuleSetError;

use crate::Rule;
use crate::invocations::Invocations;
use crate::window_pattern::WindowPattern;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::policy::Policy;
use hyprhook_core_window::change::WindowChange;
use regex::RegexSet;

#[derive(Clone, Debug)]
pub struct RuleSet {
    rules: Vec<Rule>,
    class_expressions: RegexSet,
    title_expressions: RegexSet,
}

impl Layer for RuleSet {
    type Layer = DomainLayer;
}

impl RuleSet {
    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    pub fn universal_rule_count(&self) -> usize {
        let window_pattern = WindowPattern::default();
        self.rules
            .iter()
            .filter(|rule| *rule.window_pattern() == window_pattern)
            .count()
    }
}

impl TryFrom<Vec<Rule>> for RuleSet {
    type Error = RuleSetError;

    fn try_from(rules: Vec<Rule>) -> Result<Self, Self::Error> {
        let window_patterns = Vec::from_iter(rules.iter().map(Rule::window_pattern));
        let class_texts = window_patterns
            .iter()
            .map(|window_pattern| window_pattern.class_pattern().expression());
        let title_texts = window_patterns
            .iter()
            .map(|window_pattern| window_pattern.title_pattern().expression());
        let class_expressions = RegexSet::new(class_texts)
            .map_err(|error| RuleSetError::ClassPattern { error })?;
        let title_expressions = RegexSet::new(title_texts)
            .map_err(|error| RuleSetError::TitlePattern { error })?;
        Ok(Self {
            rules,
            class_expressions,
            title_expressions,
        })
    }
}

impl Policy<WindowChange> for RuleSet {
    type Reaction = Invocations;

    fn compute_reaction(&self, window_change: &WindowChange) -> Self::Reaction {
        let window = window_change.window();
        let occasion = window_change.occasion();
        let class_index_set = self.class_expressions.matches(window.window_class().text());
        let title_index_set = self.title_expressions.matches(window.window_title().text());
        class_index_set
            .iter()
            .filter(|rule_index| title_index_set.matched(*rule_index))
            .filter_map(|rule_index| self.rules[rule_index].hooks().maybe_invocation(occasion))
            .cloned()
            .collect()
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;
    #[cfg(test)]
    use crate::hooks::hook::Hook;
    #[cfg(test)]
    use fixture::rule_factory;
    #[cfg(test)]
    use hyprhook_core_invocation::tests::fixture::invocation_factory;
    #[cfg(test)]
    use hyprhook_core_window::change::occasion::Occasion;
    #[cfg(test)]
    use hyprhook_core_window::tests::fixture::window_factory;

    pub mod fixture {
        use crate::Rule;
        use crate::hooks::Hooks;
        use crate::hooks::hook::Hook;
        use crate::window_pattern::WindowPattern;
        use crate::window_pattern::pattern::Pattern;

        pub fn rule_factory(
            class_expression: Option<&str>,
            title_expression: Option<&str>,
            hooks: &[Hook],
        ) -> Rule {
            let class_pattern = Pattern::from(class_expression.map(String::from));
            let title_pattern = Pattern::from(title_expression.map(String::from));
            let window_pattern = WindowPattern::from((class_pattern, title_pattern));
            let hooks = Hooks::from_iter(hooks.iter().cloned());
            Rule::from((window_pattern, hooks))
        }
    }

    #[cfg(test)]
    mod helper {
        use super::*;

        pub(super) fn count_invocations(
            class_expression: Option<&str>,
            title_expression: Option<&str>,
            class_text: &str,
            title_text: &str,
        ) -> usize {
            let invocation = invocation_factory("hyprctl", &[]);
            let hook = Hook::from((Occasion::FocusGain, invocation));
            let rule = rule_factory(class_expression, title_expression, &[hook]);
            let rule_set = RuleSet::try_from(vec![rule]).unwrap();
            let window = window_factory(class_text, title_text);
            let window_change = WindowChange::from((Occasion::FocusGain, window));
            rule_set
                .compute_reaction(&window_change)
                .into_iter()
                .count()
        }
    }

    #[test]
    fn a_class_pattern_matches_the_class() {
        let class = Some("^gamescope$");

        assert_eq!(
            helper::count_invocations(class, None, "gamescope", "any"),
            1
        );
        assert_eq!(helper::count_invocations(class, None, "kitty", "any"), 0);
    }

    #[test]
    fn a_pattern_without_anchors_matches_a_part() {
        let class = Some("scope");

        assert_eq!(
            helper::count_invocations(class, None, "gamescope", "any"),
            1
        );
    }

    #[test]
    fn a_title_pattern_matches_the_title() {
        let title = Some("^Counter-Strike 2$");

        assert_eq!(
            helper::count_invocations(None, title, "any", "Counter-Strike 2"),
            1
        );
        assert_eq!(
            helper::count_invocations(None, title, "any", "Counter-Strike"),
            0
        );
    }

    #[test]
    fn a_rule_with_both_patterns_matches_only_a_window_that_matches_both() {
        let class = Some("^gamescope$");
        let title = Some("^Counter-Strike 2$");

        assert_eq!(
            helper::count_invocations(class, title, "gamescope", "Counter-Strike 2"),
            1
        );
        assert_eq!(
            helper::count_invocations(class, title, "gamescope", "Steam"),
            0
        );
        assert_eq!(
            helper::count_invocations(class, title, "kitty", "Counter-Strike 2"),
            0
        );
        assert_eq!(helper::count_invocations(class, title, "kitty", "Steam"), 0);
    }

    #[test]
    fn a_rule_without_a_pattern_matches_every_window() {
        assert_eq!(helper::count_invocations(None, None, "kitty", "~/"), 1);
        assert_eq!(helper::count_invocations(None, None, "", ""), 1);
        assert_eq!(helper::count_invocations(None, None, "kitty", "a\nb"), 1);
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
        let rules = vec![
            rule_factory(Some("^kitty$"), None, &first_hook),
            rule_factory(Some("^firefox$"), None, &first_hook),
            rule_factory(Some("^kitty$"), None, &last_hook),
            rule_factory(None, None, &title_hook),
        ];
        let rule_set = RuleSet::try_from(rules).unwrap();
        let window_change = WindowChange::from((Occasion::Creation, window_factory("kitty", "~/")));

        let reaction = rule_set.compute_reaction(&window_change);

        let expectation = Invocations::from_iter(invocations[..2].iter().cloned());
        assert_eq!(reaction, expectation);
    }

    #[test]
    fn a_rule_set_counts_its_rules_and_the_universal_ones_among_them() {
        let rules = vec![
            rule_factory(Some("^kitty$"), None, &[]),
            rule_factory(None, None, &[]),
        ];

        let rule_set = RuleSet::try_from(rules).unwrap();

        assert_eq!(rule_set.rule_count(), 2);
        assert_eq!(rule_set.universal_rule_count(), 1);
    }

    #[test]
    fn a_rule_set_without_rules_has_no_reaction() {
        let rule_set = RuleSet::try_from(Vec::new()).unwrap();
        let window_change = WindowChange::from((Occasion::Creation, window_factory("kitty", "~/")));

        let invocations = rule_set.compute_reaction(&window_change);

        assert_eq!(rule_set.rule_count(), 0);
        assert_eq!(invocations, Invocations::default());
    }

    #[test]
    fn an_invalid_class_pattern_is_an_error() {
        let rule = rule_factory(Some("[invalid"), None, &[]);

        let error = RuleSet::try_from(vec![rule]).unwrap_err();

        let text = error.to_string();
        assert!(text.starts_with("the class of a rule is no valid regex: "));
    }

    #[test]
    fn an_invalid_title_pattern_is_an_error() {
        let rule = rule_factory(None, Some("[invalid"), &[]);

        let error = RuleSet::try_from(vec![rule]).unwrap_err();

        let text = error.to_string();
        assert!(text.starts_with("the title of a rule is no valid regex: "));
    }
}
