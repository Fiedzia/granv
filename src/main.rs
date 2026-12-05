mod commands;
mod formats;
mod layouts;
mod models;
mod renderer;
mod templates;
mod utils;

use clap::Parser;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};

use crate::commands::definitions::inspect::InspectCommands;
use commands::definitions::graph::load::SourceCommand as GraphSourceCommand;
use commands::definitions::graph::{GraphCommand, GraphCommands};
use commands::definitions::tree_dir::load::SourceCommand as TreeSourceCommand;
use commands::definitions::tree_dir::{TreeCommand, TreeCommands};
use commands::definitions::{Cli, TopLevelCommands};

use commands::tree_dir::load::directory::build_tree;
use formats::svg::tree_dir::export_dirtree_svg;
use layouts::tree_dir_svg::layout_dirtree_nodes_and_lines_svg;
use renderer::svg::{render_svg_line_templates, render_svg_node_templates};
use templates::askama::tree_dir_svg::plain::{
    AskamaDirTreeLineTemplateSVGPlain, AskamaDirTreeNodeTemplateSVGPlain, RenderLineSVG,
    RenderNodeSVG,
};
use utils::fonts::list_fonts;

fn main() -> Result<(), String> {
    let cli = Cli::parse();

    match cli.command {
        TopLevelCommands::Graph(graph_commands_wrapper) => {
            let cmd_chain = GraphCommand::parse_from(graph_commands_wrapper.commands);
            match cmd_chain.command {
                GraphCommands::Load(load_command) => match load_command.command {
                    GraphSourceCommand::File(file) => {
                        println!("file::{}", file.path);
                    }
                },
            }
        }

        TopLevelCommands::Tree(tree_commands_wrapper) => {
            let cmd_chain = TreeCommand::parse_from(tree_commands_wrapper.commands);

            match cmd_chain.command {
                TreeCommands::Load(load_command) => match load_command.command {
                    TreeSourceCommand::Directory(directory) => {
                        //println!("directory::{:?}", directory);

                        let m = MultiProgress::new();
                        let sty =
                            ProgressStyle::with_template("{prefix:.bold.dim} {spinner} {wide_msg}")
                                .unwrap();

                        let pb = m.add(ProgressBar::new(0));
                        pb.set_style(sty.clone());
                        pb.set_message("Loading directory");

                        // load tree data
                        let tree = build_tree(&directory, Some(&pb))?;

                        //render node templates
                        let pb = m.add(ProgressBar::new(tree.tree.nodes().len() as u64));
                        let render_style = ProgressStyle::with_template(
                            "[{elapsed_precise}] {bar:40} {pos:>7}/{len:7} {msg}",
                        )
                        .unwrap();
                        pb.set_style(render_style);
                        pb.set_message("Rendering node templates");

                        let font_family = "FreeMono";
                        let font_size: u32 = 10; //pt

                        let template_render_ref = AskamaDirTreeNodeTemplateSVGPlain::render;
                        let rendered_node_templates = render_svg_node_templates(
                            &tree,
                            template_render_ref,
                            Some(&pb),
                            &font_family,
                            &font_size,
                        );

                        //layout node templates
                        let layout_style = ProgressStyle::with_template(
                            "[{elapsed_precise}] {bar:40} {pos:>7}/{len:7} {msg}",
                        )
                        .unwrap();

                        let pb = m.add(ProgressBar::new(tree.tree.nodes().len() as u64));
                        pb.set_style(layout_style);
                        pb.set_message("Generating layout");

                        //
                        let (node_layouts, line_layouts, (width, height)) =
                            layout_dirtree_nodes_and_lines_svg(
                                &tree,
                                &rendered_node_templates,
                                Some(&pb),
                            )?;
                        //render lines
                        let pb = m.add(ProgressBar::new(line_layouts.len() as u64));
                        pb.set_message("Rendering line templates");
                        let template_render_ref = AskamaDirTreeLineTemplateSVGPlain::render;
                        let rendered_line_templates = render_svg_line_templates(
                            &line_layouts,
                            template_render_ref,
                            Some(&pb),
                        );

                        //generate final svg file
                        let pb = m.add(ProgressBar::new(tree.tree.nodes().len() as u64));
                        let export_style = ProgressStyle::with_template(
                            "[{elapsed_precise}] {bar:40} {pos:>7}/{len:7} {msg}",
                        )
                        .unwrap();
                        pb.set_style(export_style);
                        pb.set_message("Generating svg file");

                        export_dirtree_svg(
                            &rendered_node_templates,
                            &node_layouts,
                            &rendered_line_templates,
                            &line_layouts,
                            width,
                            height,
                            Some(&pb),
                        )?;

                        let svg_data = std::fs::read("dirtree.svg").unwrap();
                        let mut svg_opt = resvg::usvg::Options::default();
                        svg_opt.fontdb_mut().load_system_fonts();
                        let svg_tree = resvg::usvg::Tree::from_data(&svg_data, &svg_opt).unwrap();
                        let pixmap_size = svg_tree.size().to_int_size();
                        //println!("w={}, h={}", pixmap_size.width(), pixmap_size.height());
                        let mut pixmap = resvg::tiny_skia::Pixmap::new(
                            pixmap_size.width(),
                            pixmap_size.height(),
                        )
                        .unwrap();
                        resvg::render(
                            &svg_tree,
                            resvg::tiny_skia::Transform::default(),
                            &mut pixmap.as_mut(),
                        );
                        pixmap.save_png("dirtree.png").unwrap();
                    }
                    _ => {}
                },
            }
        }
        TopLevelCommands::Inspect(inspect_commands) => match inspect_commands.commands {
            InspectCommands::Fonts(_fonts) => {
                list_fonts();
            }
        },
    };
    Ok(())
}
