use crate::adapters::Adapters;
use crate::arguments::Arguments;
use crate::arguments::request::Request;
use clap::CommandFactory;
use clap_complete::Shell;
use domain_driven_design_application::command::CommandHandler;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use hyprhook_application::journal::Journal as JournalPort;
use hyprhook_application::journal::severity::Severity;
use hyprhook_application::watch::Watch;
use hyprhook_application::window_watch::WindowWatch;
use hyprhook_infrastructure_journal_tracing_subscriber::Journal;
use hyprhook_infrastructure_rule_source_file_system::configuration_path::ConfigurationPath;
use std::io::{self, Write};
use std::process::ExitCode;
use tokio::runtime::{Builder, Runtime};

#[derive(Clone, Debug)]
pub(crate) struct CommandLine {
    arguments: Arguments,
    journal: Journal,
}

impl Layer for CommandLine {
    type Layer = PresentationLayer;
}

impl From<(Arguments, Journal)> for CommandLine {
    fn from((arguments, journal): (Arguments, Journal)) -> Self {
        Self { arguments, journal }
    }
}

impl CommandLine {
    pub(crate) fn try_respond_exit_code(&self, output: impl Write) -> io::Result<ExitCode> {
        match self.arguments.maybe_request() {
            Some(Request::Completions { shell }) => Self::try_write_completions(*shell, output),
            None => Builder::new_multi_thread()
                .enable_all()
                .build()
                .map(|runtime| self.watch_windows(&runtime)),
        }
    }

    fn try_write_completions(shell: Shell, mut output: impl Write) -> io::Result<ExitCode> {
        let mut completions = Vec::new();
        let mut command = Arguments::command();
        clap_complete::generate(shell, &mut command, "hyprhook", &mut completions);
        output.write_all(&completions).map(|()| ExitCode::SUCCESS)
    }

    fn watch_windows(&self, runtime: &Runtime) -> ExitCode {
        let configuration_path = ConfigurationPath::from(self.arguments.maybe_config().cloned());
        let journal = self.journal.clone();
        let adapters = Adapters::from((runtime.handle(), configuration_path, journal));
        let watch = Watch::from(adapters);
        let window_watch = WindowWatch::from(());
        match runtime.block_on(watch.dispatch_command(window_watch)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                self.journal.record_entry(Severity::Error, &error);
                ExitCode::FAILURE
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    mod helper {
        use super::*;

        pub(super) fn command_line_factory(arguments: &[&str]) -> CommandLine {
            let arguments = Arguments::parse_from(arguments);
            CommandLine::from((arguments, Journal::from(())))
        }

        pub(super) fn config_path(file_name: &str) -> String {
            format!("{}/tests/assets/{file_name}", env!("CARGO_MANIFEST_DIR"))
        }
    }

    #[test]
    fn the_completions_for_every_shell_name_the_program() {
        for shell in ["bash", "fish", "zsh"] {
            let command_line = helper::command_line_factory(&["hyprhook", "completions", shell]);
            let mut output = Vec::new();

            let exit_code = command_line.try_respond_exit_code(&mut output).unwrap();

            assert_eq!(exit_code, ExitCode::SUCCESS);
            assert!(String::from_utf8(output).unwrap().contains("hyprhook"));
        }
    }

    #[test]
    fn a_configuration_without_rules_ends_with_success() {
        let path = helper::config_path("empty.toml");
        let command_line = helper::command_line_factory(&["hyprhook", "--config", &path]);

        let exit_code = command_line.try_respond_exit_code(Vec::new()).unwrap();

        assert_eq!(exit_code, ExitCode::SUCCESS);
    }

    #[test]
    fn an_absent_explicit_configuration_ends_with_a_failure() {
        let path = helper::config_path("absent.toml");
        let command_line = helper::command_line_factory(&["hyprhook", "-c", &path]);

        let exit_code = command_line.try_respond_exit_code(Vec::new()).unwrap();

        assert_eq!(exit_code, ExitCode::FAILURE);
    }

    #[test]
    fn a_pattern_that_is_no_regular_expression_ends_with_a_failure() {
        let path = helper::config_path("pattern_error.toml");
        let command_line = helper::command_line_factory(&["hyprhook", "--config", &path]);

        let exit_code = command_line.try_respond_exit_code(Vec::new()).unwrap();

        assert_eq!(exit_code, ExitCode::FAILURE);
    }
}
