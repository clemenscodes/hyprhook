use crate::record::rule::set::RuleSetRecord;
use domain_driven_design_application::port::DrivenPort;
use std::error::Error;
use std::fmt::Display;

pub trait RuleSource: DrivenPort + Display {
    type RuleSourceError: Error + Send + Sync + 'static;

    fn try_read_rules(&self) -> Result<RuleSetRecord, Self::RuleSourceError>;
}
