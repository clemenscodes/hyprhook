use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use hyprland::error::HyprError;
use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub enum CompositorError {
    Instance { error: HyprError },
    ListenerClosure,
}

impl Layer for CompositorError {
    type Layer = InfrastructureLayer;
}

impl From<HyprError> for CompositorError {
    fn from(error: HyprError) -> Self {
        Self::Instance { error }
    }
}

impl fmt::Display for CompositorError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Instance { error } => {
                write!(
                    formatter,
                    "the IPC of Hyprland failed, is Hyprland running and HYPRLAND_INSTANCE_SIGNATURE set? {error}"
                )
            }
            Self::ListenerClosure => {
                write!(formatter, "the listener for the events of Hyprland ended")
            }
        }
    }
}

impl Error for CompositorError {}
