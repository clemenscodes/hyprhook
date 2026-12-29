use alloc::collections::BTreeMap;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use hyprhook_core_window::Window;
use hyprhook_core_window::address::WindowAddress;
use hyprhook_core_window::creation::WindowCreation;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct OpenWindows {
    windows: BTreeMap<WindowAddress, Window>,
}

impl Layer for OpenWindows {
    type Layer = DomainLayer;
}

impl ValueObject for OpenWindows {}

impl From<BTreeMap<WindowAddress, Window>> for OpenWindows {
    fn from(windows: BTreeMap<WindowAddress, Window>) -> Self {
        Self { windows }
    }
}

impl From<OpenWindows> for BTreeMap<WindowAddress, Window> {
    fn from(open_windows: OpenWindows) -> Self {
        let OpenWindows { windows } = open_windows;
        windows
    }
}

impl FromIterator<WindowCreation> for OpenWindows {
    fn from_iter<Sequence: IntoIterator<Item = WindowCreation>>(sequence: Sequence) -> Self {
        let mut windows = BTreeMap::new();
        for window_creation in sequence {
            let window_address = window_creation.window_address().clone();
            let window = window_creation.window().clone();
            windows.insert(window_address, window);
        }
        Self { windows }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hyprhook_core_window::creation::tests::fixture::window_creation_factory;
    use hyprhook_core_window::tests::fixture::window_factory;

    #[test]
    fn open_windows_contain_every_window_by_its_address() {
        let window_creations = [("0x1", "kitty", "~/"), ("0x2", "firefox", "GitHub")].map(
            |(address_text, class_text, title_text)| {
                window_creation_factory(address_text, window_factory(class_text, title_text))
            },
        );

        let open_windows = OpenWindows::from_iter(window_creations.clone());

        let windows = BTreeMap::from(open_windows.clone());
        assert_eq!(windows.len(), window_creations.len());
        for window_creation in &window_creations {
            let window_address = window_creation.window_address();
            assert_eq!(windows.get(window_address), Some(window_creation.window()));
        }
        assert_eq!(OpenWindows::from(windows), open_windows);
    }
}
