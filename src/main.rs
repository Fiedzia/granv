mod commands;
mod formats;
mod layouts;
mod models;
mod renderer;
mod templates;
mod utils;

use anyhow::{Error, anyhow};
use bumpalo::Bump;
use clap::Parser;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use lasso::Rodeo;

use crate::commands::definitions::inspect::InspectCommands;
use commands::definitions::graph::load::SourceCommand as GraphSourceCommand;
use commands::definitions::graph::{GraphCommand, GraphCommands};
use commands::definitions::template::plain::TemplatePlainCommand;
use commands::definitions::tree_dir::layout::{LayoutClassicCommand, TreeDirSVGLayout};
use commands::definitions::tree_dir::load::SourceCommand as TreeSourceCommand;
use commands::definitions::tree_dir::{TreeCommand, TreeCommands};
use commands::definitions::{Cli, TopLevelCommands};

use commands::tree_dir::load::directory::build_tree;
use formats::svg::tree_dir::export_tree_dir_svg;
use layouts::tree_dir_svg::{
    layout_tree_dir_svg_classic_nodes_and_lines, layout_tree_dir_svg_topdown_nodes_and_lines,
};
use renderer::svg::{render_svg_line_templates, render_svg_node_templates};
use templates::askama::tree_dir_svg::plain::{
    AskamaTreeDirLineTemplateSVGPlain, AskamaTreeDirNodeTemplateSVGPlain, RenderLineSVG,
    RenderNodeSVG,
};
use utils::fonts::list_fonts;

fn main() -> Result<(), Error> {
    let cli = Cli::parse();

    let arena = Bump::new();
    let mut rodeo = Rodeo::default(); //string interner, converts String to u32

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
            let mut tree_opt = None;
            let mut template_cmd_opt = None;
            let mut layout_cmd_opt: Option<TreeDirSVGLayout> = None;
            //let mur renerer =

            let m = MultiProgress::new();
            let sty =
                ProgressStyle::with_template("{prefix:.bold.dim} {spinner} {wide_msg}").unwrap();

            let pb = m.add(ProgressBar::new(0));
            pb.set_style(sty.clone());
            pb.set_message("Loading directory");

            for cmd_parts in tree_commands_wrapper.commands.split(|s| *s == "+") {
                let cmd = TreeCommand::parse_from(cmd_parts);
                match cmd.command {
                    TreeCommands::Load(load_command) => match load_command.command {
                        TreeSourceCommand::Directory(directory) => {
                            // load tree data
                            tree_opt = Some(build_tree(&directory, Some(&pb), &arena, &mut rodeo)?);
                            pb.finish_and_clear();
                        }
                        _ => {}
                    },

                    TreeCommands::RenderSVG(_render_svg_command) => {}
                    TreeCommands::TemplatePlain(template_plain_command) => {
                        template_cmd_opt = Some(template_plain_command);
                    }
                    TreeCommands::LayoutClassic(layout_classic_command) => {
                        layout_cmd_opt = Some(TreeDirSVGLayout::Classic(layout_classic_command))
                    }
                    TreeCommands::LayoutTopDown(layout_topdown_command) => {
                        layout_cmd_opt = Some(TreeDirSVGLayout::TopDown(layout_topdown_command))
                    }
                }
            }

            let tree = tree_opt
                .ok_or("use load command to populate tree")
                .map_err(|e| anyhow!("{}", e))?;
            //default to plain template, if not explicitely set, use defaults
            let noargs: &[&str] = &[];
            let template_cmd: TemplatePlainCommand =
                template_cmd_opt.unwrap_or_else(|| TemplatePlainCommand::parse_from(noargs));
            let layout_cmd: TreeDirSVGLayout = layout_cmd_opt.unwrap_or_else(|| {
                TreeDirSVGLayout::Classic(LayoutClassicCommand::parse_from(noargs))
            });
            //render node templates
            let pb = m.add(ProgressBar::new(tree.tree.nodes().len() as u64));
            let render_style =
                ProgressStyle::with_template("[{elapsed_precise}] {bar:40} {pos:>7}/{len:7} {msg}")
                    .unwrap();
            pb.set_style(render_style);
            pb.set_message("Rendering node templates");

            let template_render_ref = AskamaTreeDirNodeTemplateSVGPlain::render;
            let rendered_node_templates = render_svg_node_templates(
                &tree,
                template_render_ref,
                Some(&pb),
                template_cmd.clone(),
                &rodeo,
            );
            pb.finish_and_clear();

            //layout node templates
            let layout_style =
                ProgressStyle::with_template("[{elapsed_precise}] {bar:40} {pos:>7}/{len:7} {msg}")
                    .unwrap();

            let pb = m.add(ProgressBar::new(tree.tree.nodes().len() as u64));
            pb.set_style(layout_style);
            pb.set_message("Generating layout");

            //
            let (node_layouts, line_layouts, (width, height)) = match layout_cmd {
                TreeDirSVGLayout::Classic(_classic_cmd) => {
                    layout_tree_dir_svg_classic_nodes_and_lines(
                        &tree,
                        &rendered_node_templates,
                        Some(&pb),
                    )
                    .map_err(|e| anyhow!("{}", e))?
                }
                TreeDirSVGLayout::TopDown(_topdown_cmd) => {
                    layout_tree_dir_svg_topdown_nodes_and_lines(
                        &tree,
                        &rendered_node_templates,
                        Some(&pb),
                    )
                    .map_err(|e| anyhow!("{}", e))?
                }
            };
            pb.finish_and_clear();
            //render lines
            let pb = m.add(ProgressBar::new(line_layouts.len() as u64));
            pb.set_message("Rendering line templates");
            let template_render_ref = AskamaTreeDirLineTemplateSVGPlain::render;
            let rendered_line_templates =
                render_svg_line_templates(&line_layouts, template_render_ref, Some(&pb));
            pb.finish_and_clear();

            //generate final svg file
            let pb = m.add(ProgressBar::new(tree.tree.nodes().len() as u64));
            let export_style =
                ProgressStyle::with_template("[{elapsed_precise}] {bar:40} {pos:>7}/{len:7} {msg}")
                    .unwrap();
            pb.set_style(export_style);
            pb.set_message("Generating svg file");

            export_tree_dir_svg(
                &rendered_node_templates,
                &node_layouts,
                &rendered_line_templates,
                &line_layouts,
                width,
                height,
                Some(&pb),
            )
            .map_err(|e| anyhow!("{}", e))?;
            pb.finish_and_clear();

            /*let svg_data = std::fs::read("dirtree.svg").unwrap();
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
            pixmap.save_png("dirtree.png").unwrap();*/
        }
        TopLevelCommands::Inspect(inspect_commands) => match inspect_commands.commands {
            InspectCommands::Fonts(_fonts) => {
                list_fonts();
            }
        },
    };
    Ok(())
}
