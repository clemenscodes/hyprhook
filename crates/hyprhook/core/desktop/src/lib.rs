#![no_std]

extern crate alloc;

pub mod open_windows;
pub mod transition;

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use hyprhook_core_window::Window;
use hyprhook_core_window::address::WindowAddress;
use hyprhook_core_window::change::WindowChange;
use hyprhook_core_window::change::occasion::Occasion;
use hyprhook_core_window::creation::WindowCreation;
use hyprhook_core_window::event::WindowEvent;
use open_windows::OpenWindows;
use transition::Transition;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Desktop {
    open_windows: OpenWindows,
    focused_window: Window,
}

impl Layer for Desktop {
    type Layer = DomainLayer;
}

impl ValueObject for Desktop {}

impl From<(OpenWindows, Window)> for Desktop {
    fn from((open_windows, focused_window): (OpenWindows, Window)) -> Self {
        Self {
            open_windows,
            focused_window,
        }
    }
}

impl Desktop {
    pub fn receive_event(self, window_event: WindowEvent) -> Transition {
        match window_event {
            WindowEvent::Creation { window_creation } => self.add_window(window_creation),
            WindowEvent::Closure { window_address } => self.remove_window(window_address),
            WindowEvent::Focus { window } => self.focus_window(window),
        }
    }

    fn add_window(self, window_creation: WindowCreation) -> Transition {
        let Self {
            open_windows,
            focused_window,
        } = self;
        let window = window_creation.window().clone();
        let window_address = window_creation.window_address().clone();
        let mut windows = BTreeMap::from(open_windows);
        windows.insert(window_address, window.clone());
        let next_desktop = Self::from((OpenWindows::from(windows), focused_window));
        let window_change = WindowChange::from((Occasion::Creation, window));
        Transition::from((next_desktop, vec![window_change]))
    }

    fn remove_window(self, window_address: WindowAddress) -> Transition {
        let Self {
            open_windows,
            focused_window,
        } = self;
        let mut windows = BTreeMap::from(open_windows);
        let maybe_window = windows.remove(&window_address);
        let next_desktop = Self::from((OpenWindows::from(windows), focused_window));
        let window_changes = Vec::from_iter(
            maybe_window.map(|window| WindowChange::from((Occasion::Closure, window))),
        );
        Transition::from((next_desktop, window_changes))
    }

    fn focus_window(self, window: Window) -> Transition {
        let Self {
            open_windows,
            focused_window,
        } = self;
        let next_desktop = Self::from((open_windows, window.clone()));
        let focus_loss = WindowChange::from((Occasion::FocusLoss, focused_window));
        let focus_gain = WindowChange::from((Occasion::FocusGain, window));
        Transition::from((next_desktop, vec![focus_loss, focus_gain]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use hyprhook_core_window::creation::tests::fixture::window_creation_factory;
    use hyprhook_core_window::tests::fixture::window_factory;

    #[test]
    fn a_window_creation_adds_the_window_and_yields_its_change() {
        let window = window_factory("kitty", "~/");
        let window_creation = window_creation_factory("0x1", window.clone());
        let window_event = WindowEvent::Creation {
            window_creation: window_creation.clone(),
        };

        let transition = Desktop::default().receive_event(window_event);

        let window_change = WindowChange::from((Occasion::Creation, window));
        let open_windows = OpenWindows::from_iter([window_creation]);
        assert_eq!(transition.window_changes(), [window_change]);
        assert_eq!(
            Desktop::from(transition),
            Desktop::from((open_windows, Window::default()))
        );
    }

    #[test]
    fn a_closure_removes_the_window_and_yields_the_window_of_its_creation() {
        let window = window_factory("kitty", "~/");
        let window_creation = window_creation_factory("0x1", window.clone());
        let window_address = window_creation.window_address().clone();
        let open_windows = OpenWindows::from_iter([window_creation]);
        let desktop = Desktop::from((open_windows, Window::default()));

        let transition = desktop.receive_event(WindowEvent::Closure { window_address });

        let window_change = WindowChange::from((Occasion::Closure, window));
        assert_eq!(transition.window_changes(), [window_change]);
        assert_eq!(Desktop::from(transition), Desktop::default());
    }

    #[test]
    fn a_closure_with_an_unknown_address_yields_no_change() {
        let window_address = WindowAddress::from(String::from("0xdead"));

        let transition = Desktop::default().receive_event(WindowEvent::Closure { window_address });

        assert_eq!(transition.window_changes(), []);
        assert_eq!(Desktop::from(transition), Desktop::default());
    }

    #[test]
    fn a_focus_yields_the_loss_before_the_gain_and_changes_the_focused_window() {
        let focused_window = window_factory("firefox", "GitHub");
        let window = window_factory("kitty", "~/");
        let desktop = Desktop::from((OpenWindows::default(), focused_window.clone()));
        let window_event = WindowEvent::Focus {
            window: window.clone(),
        };

        let transition = desktop.receive_event(window_event);

        let focus_loss = WindowChange::from((Occasion::FocusLoss, focused_window));
        let focus_gain = WindowChange::from((Occasion::FocusGain, window.clone()));
        assert_eq!(transition.window_changes(), [focus_loss, focus_gain]);
        assert_eq!(
            Desktop::from(transition),
            Desktop::from((OpenWindows::default(), window))
        );
    }
}
