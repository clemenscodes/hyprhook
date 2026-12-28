use crate::record::window::WindowRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use hyprhook_core_window::Window;
use hyprhook_core_window::address::WindowAddress;
use hyprhook_core_window::creation::WindowCreation;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CreationRecord {
    address_text: String,
    window_record: WindowRecord,
}

impl Layer for CreationRecord {
    type Layer = ApplicationLayer;
}

impl From<(String, WindowRecord)> for CreationRecord {
    fn from((address_text, window_record): (String, WindowRecord)) -> Self {
        Self {
            address_text,
            window_record,
        }
    }
}

impl From<CreationRecord> for WindowCreation {
    fn from(creation_record: CreationRecord) -> Self {
        let CreationRecord {
            address_text,
            window_record,
        } = creation_record;
        let window_address = WindowAddress::from(address_text);
        let window = Window::from(window_record);
        Self::from((window_address, window))
    }
}
