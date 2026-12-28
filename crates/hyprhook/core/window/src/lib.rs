#![no_std]

extern crate alloc;

pub mod address;
pub mod change;
pub mod class;
pub mod creation;
pub mod event;
pub mod title;

use class::WindowClass;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use title::WindowTitle;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Window {
    window_class: WindowClass,
    window_title: WindowTitle,
}

impl Layer for Window {
    type Layer = DomainLayer;
}

impl ValueObject for Window {}

impl Window {
    pub fn window_class(&self) -> &WindowClass {
        &self.window_class
    }

    pub fn window_title(&self) -> &WindowTitle {
        &self.window_title
    }
}

impl From<(WindowClass, WindowTitle)> for Window {
    fn from((window_class, window_title): (WindowClass, WindowTitle)) -> Self {
        Self {
            window_class,
            window_title,
        }
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;

    pub mod fixture {
        use crate::Window;
        use crate::class::WindowClass;
        use crate::title::WindowTitle;
        use alloc::string::String;

        pub fn window_factory(class_text: &str, title_text: &str) -> Window {
            let window_class = WindowClass::from(String::from(class_text));
            let window_title = WindowTitle::from(String::from(title_text));
            Window::from((window_class, window_title))
        }
    }

    #[test]
    fn a_window_yields_its_class_and_its_title() {
        let window = fixture::window_factory("kitty", "~/");

        let window_class = window.window_class();
        let window_title = window.window_title();

        assert_eq!(window_class.text(), "kitty");
        assert_eq!(window_title.text(), "~/");
    }

    #[test]
    fn the_default_window_has_an_empty_class_and_an_empty_title() {
        let window = Window::default();

        assert_eq!(window, fixture::window_factory("", ""));
    }
}
