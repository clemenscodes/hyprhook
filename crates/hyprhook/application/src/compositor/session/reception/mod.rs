use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use hyprhook_core_window::event::WindowEvent;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Reception {
    Event { window_event: WindowEvent },
    SessionEnd,
}

impl Layer for Reception {
    type Layer = ApplicationLayer;
}
