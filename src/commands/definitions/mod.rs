pub mod graph;
pub mod inspect;
pub mod render;
pub mod template;
pub mod tree_dir;

use crate::commands::definitions::graph::GraphCommandsWrapper;
use crate::commands::definitions::inspect::InspectCommandsWrapper;
use crate::commands::definitions::tree_dir::TreeCommandsWrapper;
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
