use clap::Parser;

#[derive(Clone, Debug, Parser)]
#[clap(no_binary_name(true))]
pub struct LayoutClassicCommand {}

#[derive(Clone, Debug, Parser)]
#[clap(no_binary_name(true))]
pub struct LayoutTopDownCommand {}

#[derive(Clone, Debug, Parser)]
pub enum TreeDirSVGLayout {
    Classic(LayoutClassicCommand),
    TopDown(LayoutTopDownCommand),
}
