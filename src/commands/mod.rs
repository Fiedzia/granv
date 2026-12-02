pub mod graph;
pub mod inspect;
pub mod tree;

use crate::commands::graph::GraphCommandsWrapper;
use crate::commands::inspect::InspectCommandsWrapper;
use crate::commands::tree::TreeCommandsWrapper;
use clap::{Parser, Subcommand};

#[derive(Clone, Debug, Subcommand)]
pub enum TopLevelCommands {
    #[command(about = "work with graphs")]
    Graph(GraphCommandsWrapper),
    #[command(about = "work with trees\n")] //separate command groups with a newline
    Tree(TreeCommandsWrapper),
    //#[command(about="work with directort trees")]
    //Dirtree(DirtreeCommandsWrapper),
    //#[command(about="work with json files")]
    //Json(JsonCommandsWrapper),

    //Internal info
    #[command(about = "commands related to Granv itself\n")]
    Inspect(InspectCommandsWrapper),
}

#[derive(Clone, Debug, Parser)]
pub struct Cli {
    #[command(subcommand)]
    pub command: TopLevelCommands,
}
