use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use hyprhook_core_invocation::Invocation;
use std::error::Error;
use std::fmt;
use tokio::sync::mpsc::error::TrySendError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HookQueueError {
    Overflow { invocation: Invocation },
    Closure { invocation: Invocation },
}

impl Layer for HookQueueError {
    type Layer = InfrastructureLayer;
}

impl From<TrySendError<Invocation>> for HookQueueError {
    fn from(error: TrySendError<Invocation>) -> Self {
        match error {
            TrySendError::Full(invocation) => Self::Overflow { invocation },
            TrySendError::Closed(invocation) => Self::Closure { invocation },
        }
    }
}

impl fmt::Display for HookQueueError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow { invocation } => {
                let program = invocation.program();
                write!(formatter, "hook queue full, dropping command={program}")
            }
            Self::Closure { invocation } => {
                let program = invocation.program();
                write!(formatter, "hook queue closed, dropping command={program}")
            }
        }
    }
}

impl Error for HookQueueError {}

#[cfg(test)]
mod tests {
    use super::*;
    use hyprhook_core_invocation::tests::fixture::invocation_factory;

    #[test]
    fn an_error_names_the_program_it_drops() {
        let invocation = invocation_factory("hyprctl", &[]);

        let overflow = HookQueueError::from(TrySendError::Full(invocation.clone()));
        let closure = HookQueueError::from(TrySendError::Closed(invocation));

        assert_eq!(
            overflow.to_string(),
            "hook queue full, dropping command=hyprctl"
        );
        assert_eq!(
            closure.to_string(),
            "hook queue closed, dropping command=hyprctl"
        );
    }
}
