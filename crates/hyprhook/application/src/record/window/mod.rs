pub mod creation;
pub mod event;
pub mod open_windows;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use hyprhook_core_window::Window;
use hyprhook_core_window::class::WindowClass;
use hyprhook_core_window::title::WindowTitle;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct WindowRecord {
    class_text: String,
    title_text: String,
}

impl Layer for WindowRecord {
    type Layer = ApplicationLayer;
}

impl From<(String, String)> for WindowRecord {
    fn from((class_text, title_text): (String, String)) -> Self {
        Self {
            class_text,
            title_text,
        }
    }
}

impl From<WindowRecord> for Window {
    fn from(window_record: WindowRecord) -> Self {
        let WindowRecord {
            class_text,
            title_text,
        } = window_record;
        let window_class = WindowClass::from(class_text);
        let window_title = WindowTitle::from(title_text);
        Self::from((window_class, window_title))
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;

    pub mod fixture {
        use crate::record::window::WindowRecord;

        pub fn window_record_factory(class_text: &str, title_text: &str) -> WindowRecord {
            let class_text = String::from(class_text);
            let title_text = String::from(title_text);
            WindowRecord::from((class_text, title_text))
        }
    }

    #[test]
    fn a_record_becomes_the_window_with_its_class_and_its_title() {
        let window_record = fixture::window_record_factory("kitty", "~/");

        let window = Window::from(window_record);

        assert_eq!(window.window_class().text(), "kitty");
        assert_eq!(window.window_title().text(), "~/");
    }

    #[test]
    fn the_default_record_becomes_the_default_window() {
        let window = Window::from(WindowRecord::default());

        assert_eq!(window, Window::default());
    }
}
