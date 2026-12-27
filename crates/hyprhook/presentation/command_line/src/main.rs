mod adapters;
mod arguments;
mod command_line;

use crate::arguments::Arguments;
use crate::command_line::CommandLine;
use clap::Parser;
use hyprhook_infrastructure_journal_tracing_subscriber::Journal;
use std::io::{self, stdout};
use std::process::ExitCode;

fn main() -> io::Result<ExitCode> {
    let arguments = Arguments::parse();
    let command_line = CommandLine::from((arguments, Journal::from(())));
    command_line.try_respond_exit_code(stdout())
}
