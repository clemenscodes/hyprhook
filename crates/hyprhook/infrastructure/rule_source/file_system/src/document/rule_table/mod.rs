use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use hyprhook_application::record::invocation::InvocationRecord;
use hyprhook_application::record::rule::RuleRecord;
use hyprhook_application::record::rule::hook::HookRecord;
use hyprhook_application::record::rule::hook::occasion::OccasionRecord;
use hyprhook_application::record::rule::pattern::PatternRecord;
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
    fn maybe_hook(occasion_record: OccasionRecord, command: Vec<String>) -> Option<HookRecord> {
        let mut words = command.into_iter();
        words.next().map(|program| {
            let arguments = Vec::from_iter(words);
            let invocation_record = InvocationRecord::from((program, arguments));
            HookRecord::from((occasion_record, invocation_record))
        })
    }
}

impl From<RuleTable> for RuleRecord {
    fn from(rule_table: RuleTable) -> Self {
        let RuleTable {
            class,
            title,
            creation_command,
            closure_command,
            focus_gain_command,
            focus_loss_command,
        } = rule_table;
        let class_record = PatternRecord::from(class);
        let title_record = PatternRecord::from(title);
        let maybe_hooks = [
            RuleTable::maybe_hook(OccasionRecord::Creation, creation_command),
            RuleTable::maybe_hook(OccasionRecord::Closure, closure_command),
            RuleTable::maybe_hook(OccasionRecord::FocusGain, focus_gain_command),
            RuleTable::maybe_hook(OccasionRecord::FocusLoss, focus_loss_command),
        ];
        let hook_records = Vec::from_iter(maybe_hooks.into_iter().flatten());
        Self::from((class_record, title_record, hook_records))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hyprhook_application::record::invocation::tests::fixture::invocation_record_factory;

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

        let rule_record = RuleRecord::from(rule_table);

        let commands = [
            (OccasionRecord::Creation, "obs-cli", vec!["start-recording"]),
            (OccasionRecord::Closure, "obs-cli", vec!["stop-recording"]),
            (
                OccasionRecord::FocusGain,
                "hyprctl",
                vec!["dispatch", "submap", "gaming"],
            ),
            (
                OccasionRecord::FocusLoss,
                "hyprctl",
                vec!["dispatch", "submap", "reset"],
            ),
        ];
        let hook_records = commands.map(|(occasion_record, program, arguments)| {
            let invocation_record = invocation_record_factory(program, &arguments);
            HookRecord::from((occasion_record, invocation_record))
        });
        let class_record = PatternRecord::from(Some(String::from("^gamescope$")));
        let title_record = PatternRecord::from(Some(String::from("Counter-Strike 2")));
        let expectation = RuleRecord::from((class_record, title_record, hook_records.to_vec()));
        assert_eq!(rule_record, expectation);
    }

    #[test]
    fn an_empty_command_is_no_hook() {
        let rule_table: RuleTable = toml::from_str("on_open = []").unwrap();

        let rule_record = RuleRecord::from(rule_table);

        assert_eq!(rule_record, RuleRecord::default());
    }
}
