use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fmt;
use std::io;
use std::process::ExitStatus;

#[derive(Debug)]
pub(super) enum HookReport<'entry> {
    Start {
        program: &'entry str,
    },
    ExitError {
        program: &'entry str,
        exit_status: ExitStatus,
    },
    SpawnError {
        program: &'entry str,
        error: io::Error,
    },
}

impl Layer for HookReport<'_> {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for HookReport<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Start { program } => write!(formatter, "running hook command={program}"),
            Self::ExitError {
                program,
                exit_status,
            } => {
                write!(
                    formatter,
                    "hook exited with non-zero status command={program} exit_status={exit_status}"
                )
            }
            Self::SpawnError { program, error } => {
                write!(formatter, "hook failed to spawn command={program}: {error}")
            }
        }
    }
}
