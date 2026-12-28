use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use hyprland::error::HyprError;
use hyprland::instance::Instance;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum InstanceLocation {
    Environment,
    Directory { path: PathBuf },
}

impl Layer for InstanceLocation {
    type Layer = InfrastructureLayer;
}

impl InstanceLocation {
    pub(crate) fn try_open_instance(&self) -> Result<Instance, HyprError> {
        match self {
            Self::Environment => Instance::from_current_env(),
            Self::Directory { path } => Instance::from_base_socket_path(path.clone()),
        }
    }
}
