use crate::Desktop;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use hyprhook_core_window::change::WindowChange;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Transition {
    desktop: Desktop,
    window_changes: Vec<WindowChange>,
}

impl Layer for Transition {
    type Layer = DomainLayer;
}

impl ValueObject for Transition {}

impl Transition {
    pub fn window_changes(&self) -> &[WindowChange] {
        &self.window_changes
    }
}

impl From<(Desktop, Vec<WindowChange>)> for Transition {
    fn from((desktop, window_changes): (Desktop, Vec<WindowChange>)) -> Self {
        Self {
            desktop,
            window_changes,
        }
    }
}

impl From<Transition> for Desktop {
    fn from(transition: Transition) -> Self {
        let Transition { desktop, .. } = transition;
        desktop
    }
}
