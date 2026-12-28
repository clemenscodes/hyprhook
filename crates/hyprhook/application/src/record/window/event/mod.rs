use crate::record::window::WindowRecord;
use crate::record::window::creation::CreationRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use hyprhook_core_window::Window;
use hyprhook_core_window::address::WindowAddress;
use hyprhook_core_window::creation::WindowCreation;
use hyprhook_core_window::event::WindowEvent;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EventRecord {
    Creation { creation_record: CreationRecord },
    Closure { address_text: String },
    Focus { window_record: WindowRecord },
}

impl Layer for EventRecord {
    type Layer = ApplicationLayer;
}

impl From<EventRecord> for WindowEvent {
    fn from(event_record: EventRecord) -> Self {
        match event_record {
            EventRecord::Creation { creation_record } => {
                let window_creation = WindowCreation::from(creation_record);
                Self::Creation { window_creation }
            }
            EventRecord::Closure { address_text } => {
                let window_address = WindowAddress::from(address_text);
                Self::Closure { window_address }
            }
            EventRecord::Focus { window_record } => {
                let window = Window::from(window_record);
                Self::Focus { window }
            }
        }
    }
}
