use clap::Parser;

#[derive(Clone, Debug, Parser)]
#[clap(no_binary_name(true))]
pub struct TemplatePlainCommand {
    #[arg(
        short = 'f',
        long,
        default_value = "Serif",
        help = "select font family. Provide specific name or one of Serif, SansSerif,Cursive, Fantasy, Monospace"
    )]
    pub font_family: String,
    #[arg(long, default_value = "10", help = "font size in pt")]
    pub font_size: u32,
}
