pub mod occasion;

use crate::record::invocation::InvocationRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use hyprhook_core_invocation::Invocation;
use hyprhook_core_rule::hooks::hook::Hook;
use hyprhook_core_window::change::occasion::Occasion;
use occasion::OccasionRecord;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HookRecord {
    occasion_record: OccasionRecord,
    invocation_record: InvocationRecord,
}

impl Layer for HookRecord {
    type Layer = ApplicationLayer;
}

impl From<(OccasionRecord, InvocationRecord)> for HookRecord {
    fn from((occasion_record, invocation_record): (OccasionRecord, InvocationRecord)) -> Self {
        Self {
            occasion_record,
            invocation_record,
        }
    }
}

impl From<HookRecord> for Hook {
    fn from(hook_record: HookRecord) -> Self {
        let HookRecord {
            occasion_record,
            invocation_record,
        } = hook_record;
        let occasion = Occasion::from(occasion_record);
        let invocation = Invocation::from(invocation_record);
        Self::from((occasion, invocation))
    }
}
