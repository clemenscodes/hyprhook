use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum WatchReport<'entry, RuleSourceType> {
    RuleCount {
        rule_count: usize,
        rule_source: &'entry RuleSourceType,
    },
    RuleAbsence,
    UniversalRule,
}

impl<RuleSourceType> Layer for WatchReport<'_, RuleSourceType> {
    type Layer = ApplicationLayer;
}

impl<RuleSourceType: fmt::Display> fmt::Display for WatchReport<'_, RuleSourceType> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RuleCount {
                rule_count,
                rule_source,
            } => {
                write!(
                    formatter,
                    "loaded rules count={rule_count} config={rule_source}"
                )
            }
            Self::RuleAbsence => write!(formatter, "no rules configured, nothing to do"),
            Self::UniversalRule => {
                write!(
                    formatter,
                    "rule with no class or title filter matches every window event"
                )
            }
        }
    }
}
