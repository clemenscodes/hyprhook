pub mod hook;
pub mod pattern;
pub mod set;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use hook::HookRecord;
use hyprhook_core_rule::Rule;
use hyprhook_core_rule::hooks::Hooks;
use hyprhook_core_rule::hooks::hook::Hook;
use hyprhook_core_rule::window_pattern::WindowPattern;
use hyprhook_core_rule::window_pattern::pattern::Pattern;
use pattern::PatternRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct RuleRecord {
    class_record: PatternRecord,
    title_record: PatternRecord,
    hook_records: Vec<HookRecord>,
}

impl Layer for RuleRecord {
    type Layer = ApplicationLayer;
}

impl From<(PatternRecord, PatternRecord, Vec<HookRecord>)> for RuleRecord {
    fn from(
        (class_record, title_record, hook_records): (PatternRecord, PatternRecord, Vec<HookRecord>),
    ) -> Self {
        Self {
            class_record,
            title_record,
            hook_records,
        }
    }
}

impl From<RuleRecord> for Rule {
    fn from(rule_record: RuleRecord) -> Self {
        let RuleRecord {
            class_record,
            title_record,
            hook_records,
        } = rule_record;
        let class_pattern = Pattern::from(class_record);
        let title_pattern = Pattern::from(title_record);
        let window_pattern = WindowPattern::from((class_pattern, title_pattern));
        let hooks = Hooks::from_iter(hook_records.into_iter().map(Hook::from));
        Self::from((window_pattern, hooks))
    }
}
