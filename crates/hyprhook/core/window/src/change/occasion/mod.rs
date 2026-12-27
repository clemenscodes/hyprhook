use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Occasion {
    Creation,
    Closure,
    FocusGain,
    FocusLoss,
}

impl Layer for Occasion {
    type Layer = DomainLayer;
}

impl ValueObject for Occasion {}
