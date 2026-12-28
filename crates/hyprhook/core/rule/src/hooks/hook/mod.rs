use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use hyprhook_core_invocation::Invocation;
use hyprhook_core_window::change::occasion::Occasion;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Hook {
    occasion: Occasion,
    invocation: Invocation,
}

impl Layer for Hook {
    type Layer = DomainLayer;
}

impl ValueObject for Hook {}

impl Hook {
    pub(super) fn occasion(&self) -> Occasion {
        self.occasion
    }

    pub(super) fn invocation(&self) -> &Invocation {
        &self.invocation
    }
}

impl From<(Occasion, Invocation)> for Hook {
    fn from((occasion, invocation): (Occasion, Invocation)) -> Self {
        Self {
            occasion,
            invocation,
        }
    }
}
