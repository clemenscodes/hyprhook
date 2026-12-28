use crate::record::window::event::EventRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Reception {
    Event { event_record: EventRecord },
    SessionEnd,
}

impl Layer for Reception {
    type Layer = ApplicationLayer;
}
