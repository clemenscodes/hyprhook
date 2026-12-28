pub mod severity;

use domain_driven_design_application::port::DrivenPort;
use severity::Severity;
use std::fmt::Display;

pub trait Journal: DrivenPort {
    fn record_entry(&self, severity: Severity, entry: &dyn Display);
}
