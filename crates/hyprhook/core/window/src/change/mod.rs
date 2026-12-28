pub mod occasion;

use crate::Window;
use domain_driven_design_application::domain::DomainEvent;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use occasion::Occasion;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowChange {
    occasion: Occasion,
    window: Window,
}

impl Layer for WindowChange {
    type Layer = DomainLayer;
}

impl DomainEvent for WindowChange {}

impl WindowChange {
    pub fn occasion(&self) -> Occasion {
        self.occasion
    }

    pub fn window(&self) -> &Window {
        &self.window
    }
}

impl From<(Occasion, Window)> for WindowChange {
    fn from((occasion, window): (Occasion, Window)) -> Self {
        Self { occasion, window }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_change_yields_its_occasion_and_its_window() {
        let window = Window::default();

        let window_change = WindowChange::from((Occasion::FocusGain, window.clone()));

        assert_eq!(window_change.occasion(), Occasion::FocusGain);
        assert_eq!(window_change.window(), &window);
    }
}
