use crate::Window;
use crate::address::WindowAddress;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowCreation {
    window_address: WindowAddress,
    window: Window,
}

impl Layer for WindowCreation {
    type Layer = DomainLayer;
}

impl ValueObject for WindowCreation {}

impl WindowCreation {
    pub fn window_address(&self) -> &WindowAddress {
        &self.window_address
    }

    pub fn window(&self) -> &Window {
        &self.window
    }
}

impl From<(WindowAddress, Window)> for WindowCreation {
    fn from((window_address, window): (WindowAddress, Window)) -> Self {
        Self {
            window_address,
            window,
        }
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;
    #[cfg(test)]
    use crate::class::WindowClass;
    #[cfg(test)]
    use crate::title::WindowTitle;
    #[cfg(test)]
    use alloc::string::String;

    pub mod fixture {
        use crate::Window;
        use crate::address::WindowAddress;
        use crate::creation::WindowCreation;
        use alloc::string::String;

        pub fn window_creation_factory(address_text: &str, window: Window) -> WindowCreation {
            let window_address = WindowAddress::from(String::from(address_text));
            WindowCreation::from((window_address, window))
        }
    }

    #[test]
    fn a_window_creation_yields_its_address_and_its_window() {
        let window_class = WindowClass::from(String::from("kitty"));
        let window = Window::from((window_class, WindowTitle::default()));

        let window_creation = fixture::window_creation_factory("0x1", window.clone());

        let window_address = WindowAddress::from(String::from("0x1"));
        assert_eq!(window_creation.window_address(), &window_address);
        assert_eq!(window_creation.window(), &window);
    }
}
