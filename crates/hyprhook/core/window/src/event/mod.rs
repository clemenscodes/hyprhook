use crate::Window;
use crate::address::WindowAddress;
use crate::creation::WindowCreation;
use domain_driven_design_application::domain::DomainEvent;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WindowEvent {
    Creation { window_creation: WindowCreation },
    Closure { window_address: WindowAddress },
    Focus { window: Window },
}

impl Layer for WindowEvent {
    type Layer = DomainLayer;
}

impl DomainEvent for WindowEvent {}
