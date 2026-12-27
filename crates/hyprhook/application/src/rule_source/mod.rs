use domain_driven_design_core::port::DrivenPort;
use hyprhook_core_rule::set::RuleSet;
use std::error::Error;
use std::fmt::Display;

pub trait RuleSource: DrivenPort + Display {
    type RuleSourceError: Error + Send + Sync + 'static;

    fn try_read_rule_set(&self) -> Result<RuleSet, Self::RuleSourceError>;
}
