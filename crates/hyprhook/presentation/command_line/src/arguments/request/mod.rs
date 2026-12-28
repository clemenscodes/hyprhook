use clap::Subcommand;
use clap_complete::Shell;
use domain_driven_design_application::layer::{Layer, PresentationLayer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Subcommand)]
pub(crate) enum Request {
    #[command(about = "Print a shell completion script to stdout")]
    Completions {
        #[arg(help = "Shell to generate completions for")]
        shell: Shell,
    },
}

impl Layer for Request {
    type Layer = PresentationLayer;
}
