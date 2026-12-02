pub mod fonts;

use clap::Parser;

use fonts::Fonts;

#[derive(Clone, Debug, Parser)]
pub enum InspectCommands {
    #[command(about = "list detected fonts")]
    Fonts(Fonts),
}

#[derive(Clone, Debug, Parser)]
pub struct InspectCommandsWrapper {
    #[command(subcommand)]
    pub commands: InspectCommands,
}
