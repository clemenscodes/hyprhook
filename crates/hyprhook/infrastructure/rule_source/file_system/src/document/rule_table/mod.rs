use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use hyprhook_core_invocation::Invocation;
use hyprhook_core_rule::Rule;
use hyprhook_core_rule::hooks::Hooks;
use hyprhook_core_rule::hooks::hook::Hook;
use hyprhook_core_rule::window_pattern::WindowPattern;
use hyprhook_core_rule::window_pattern::pattern::Pattern;
use hyprhook_core_window::change::occasion::Occasion;
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Deserialize)]
pub(super) struct RuleTable {
    class: Option<String>,
    title: Option<String>,
    #[serde(default, rename = "on_open")]
    creation_command: Vec<String>,
    #[serde(default, rename = "on_close")]
    closure_command: Vec<String>,
    #[serde(default, rename = "on_focus")]
    focus_gain_command: Vec<String>,
    #[serde(default, rename = "on_unfocus")]
    focus_loss_command: Vec<String>,
}

impl Layer for RuleTable {
    type Layer = InfrastructureLayer;
}

impl RuleTable {
    fn maybe_hook(occasion: Occasion, command: Vec<String>) -> Option<Hook> {
        let mut words = command.into_iter();
        words.next().map(|program| {
            let arguments = Vec::from_iter(words);
            let invocation = Invocation::from((program, arguments));
            Hook::from((occasion, invocation))
        })
    }
}

impl From<RuleTable> for Rule {
    fn from(rule_table: RuleTable) -> Self {
        let RuleTable {
            class,
            title,
            creation_command,
            closure_command,
            focus_gain_command,
            focus_loss_command,
        } = rule_table;
        let class_pattern = Pattern::from(class);
        let title_pattern = Pattern::from(title);
        let window_pattern = WindowPattern::from((class_pattern, title_pattern));
        let maybe_hooks = [
            RuleTable::maybe_hook(Occasion::Creation, creation_command),
            RuleTable::maybe_hook(Occasion::Closure, closure_command),
            RuleTable::maybe_hook(Occasion::FocusGain, focus_gain_command),
            RuleTable::maybe_hook(Occasion::FocusLoss, focus_loss_command),
        ];
        let hooks = Hooks::from_iter(maybe_hooks.into_iter().flatten());
        Self::from((window_pattern, hooks))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hyprhook_core_invocation::tests::fixture::invocation_factory;
    use hyprhook_core_rule::set::tests::fixture::rule_factory;

    #[test]
    fn a_rule_table_becomes_a_rule_with_a_hook_for_every_command() {
        let text = r#"
            class = "^gamescope$"
            title = "Counter-Strike 2"
            on_open = ["obs-cli", "start-recording"]
            on_close = ["obs-cli", "stop-recording"]
            on_focus = ["hyprctl", "dispatch", "submap", "gaming"]
            on_unfocus = ["hyprctl", "dispatch", "submap", "reset"]
        "#;
        let rule_table: RuleTable = toml::from_str(text).unwrap();

        let rule = Rule::from(rule_table);

        let commands = [
            (Occasion::Creation, "obs-cli", vec!["start-recording"]),
            (Occasion::Closure, "obs-cli", vec!["stop-recording"]),
            (
                Occasion::FocusGain,
                "hyprctl",
                vec!["dispatch", "submap", "gaming"],
            ),
            (
                Occasion::FocusLoss,
                "hyprctl",
                vec!["dispatch", "submap", "reset"],
            ),
        ];
        let hooks = commands.map(|(occasion, program, arguments)| {
            Hook::from((occasion, invocation_factory(program, &arguments)))
        });
        let expectation = rule_factory(Some("^gamescope$"), Some("Counter-Strike 2"), &hooks);
        assert_eq!(rule, expectation);
    }

    #[test]
    fn an_empty_command_is_no_hook() {
        let rule_table: RuleTable = toml::from_str("on_open = []").unwrap();

        let rule = Rule::from(rule_table);

        assert_eq!(rule, rule_factory(None, None, &[]));
    }
}
