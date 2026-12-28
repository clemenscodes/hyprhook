#![no_std]

extern crate alloc;

pub mod hooks;
pub mod invocations;
pub mod set;
pub mod window_pattern;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use hooks::Hooks;
use window_pattern::WindowPattern;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Rule {
    window_pattern: WindowPattern,
    hooks: Hooks,
}

impl Layer for Rule {
    type Layer = DomainLayer;
}

impl ValueObject for Rule {}

impl Rule {
    pub(crate) fn window_pattern(&self) -> &WindowPattern {
        &self.window_pattern
    }

    pub(crate) fn hooks(&self) -> &Hooks {
        &self.hooks
    }
}

impl From<(WindowPattern, Hooks)> for Rule {
    fn from((window_pattern, hooks): (WindowPattern, Hooks)) -> Self {
        Self {
            window_pattern,
            hooks,
        }
    }
}
