use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use hyprhook_core_window::change::occasion::Occasion;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum OccasionRecord {
    Creation,
    Closure,
    FocusGain,
    FocusLoss,
}

impl Layer for OccasionRecord {
    type Layer = ApplicationLayer;
}

impl From<OccasionRecord> for Occasion {
    fn from(occasion_record: OccasionRecord) -> Self {
        match occasion_record {
            OccasionRecord::Creation => Self::Creation,
            OccasionRecord::Closure => Self::Closure,
            OccasionRecord::FocusGain => Self::FocusGain,
            OccasionRecord::FocusLoss => Self::FocusLoss,
        }
    }
}
