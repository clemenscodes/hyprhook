use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use hyprhook_application::record::invocation::InvocationRecord;
use std::error::Error;
use std::fmt;
use tokio::sync::mpsc::error::TrySendError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HookQueueError {
    Overflow { invocation_record: InvocationRecord },
    Closure { invocation_record: InvocationRecord },
}

impl Layer for HookQueueError {
    type Layer = InfrastructureLayer;
}

impl From<TrySendError<InvocationRecord>> for HookQueueError {
    fn from(error: TrySendError<InvocationRecord>) -> Self {
        match error {
            TrySendError::Full(invocation_record) => Self::Overflow { invocation_record },
            TrySendError::Closed(invocation_record) => Self::Closure { invocation_record },
        }
    }
}

impl fmt::Display for HookQueueError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow { invocation_record } => {
                let program = invocation_record.program();
                write!(formatter, "hook queue full, dropping command={program}")
            }
            Self::Closure { invocation_record } => {
                let program = invocation_record.program();
                write!(formatter, "hook queue closed, dropping command={program}")
            }
        }
    }
}

impl Error for HookQueueError {}

#[cfg(test)]
mod tests {
    use super::*;
    use hyprhook_application::record::invocation::tests::fixture::invocation_record_factory;

    #[test]
    fn an_error_names_the_program_it_drops() {
        let invocation_record = invocation_record_factory("hyprctl", &[]);

        let overflow = HookQueueError::from(TrySendError::Full(invocation_record.clone()));
        let closure = HookQueueError::from(TrySendError::Closed(invocation_record));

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
