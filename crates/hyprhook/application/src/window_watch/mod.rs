use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct WindowWatch;

impl Layer for WindowWatch {
    type Layer = ApplicationLayer;
}

impl From<()> for WindowWatch {
    fn from(_: ()) -> Self {
        Self
    }
}
