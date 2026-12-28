pub(crate) mod request;

use crate::arguments::request::Request;
use clap::Parser;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Parser)]
#[command(
    name = "hyprhook",
    about = "Run commands on Hyprland window lifecycle and focus events"
)]
pub(crate) struct Arguments {
    #[arg(
        short,
        long,
        value_name = "PATH",
        help = "Path to TOML config file. Defaults to $XDG_CONFIG_HOME/hyprhook/config.toml"
    )]
    config: Option<PathBuf>,
    #[command(subcommand)]
    request: Option<Request>,
}

impl Layer for Arguments {
    type Layer = PresentationLayer;
}

impl Arguments {
    pub(crate) fn maybe_config(&self) -> Option<&PathBuf> {
        self.config.as_ref()
    }

    pub(crate) fn maybe_request(&self) -> Option<&Request> {
        self.request.as_ref()
    }
}
