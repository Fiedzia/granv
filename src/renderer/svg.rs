use indicatif::ProgressBar;
use lasso::Rodeo;

use crate::commands::definitions::template::plain::TemplatePlainCommand;
use crate::layouts::tree_dir_svg::LineLayout;
use crate::models::tree::{TemplateLine, TemplateNode, Tree};
use crate::templates::askama::tree_dir_svg::plain::Rendered;
use crate::utils::fonts::{FontSystem, get_rendered_text_size};

pub fn px_to_mm(size_px: u32, dpi: u32) -> u32 {
    (((size_px as f32 / dpi as f32) * 25.4f32) + 0.5).round() as u32
}

pub fn render_svg_node_templates<'a>(
    tree: &'a Tree,
    render_fn: fn(TemplateNode<'a>, u32, u32, template_cmd: TemplatePlainCommand) -> Rendered,
    progress_bar: Option<&ProgressBar>,
    template_cmd: TemplatePlainCommand,
    rodeo: &'a Rodeo,
) -> Vec<Rendered> {
    const DPI: u32 = 96;
    let root = tree.tree.root();
    let mut results: Vec<Rendered> = Vec::with_capacity(tree.tree.nodes().len());

    let mut font_system = FontSystem::new();
    for (idx, node) in tree.tree.nodes().enumerate() {
        if node == root {
            continue;
        };

        let mut max_text_width_mm = 0;
        let mut max_text_height_mm = 0;
        //TODO: cache results
        for ch in node.parent().unwrap().children() {
            let name = rodeo.resolve(ch.value());
            let (mw, mh) = get_rendered_text_size(
                &name,
                &mut font_system,
                &template_cmd.font_family,
                &template_cmd.font_size,
            );
            max_text_width_mm = std::cmp::max(max_text_width_mm, px_to_mm(mw, DPI));
            max_text_height_mm = std::cmp::max(max_text_height_mm, px_to_mm(mh, DPI));
        }

        let rendered = {
            let tn = TemplateNode::new(node, &rodeo);
            render_fn(
                tn,
                max_text_width_mm,
                max_text_height_mm,
                template_cmd.clone(),
            )
        };

        results.push(rendered);
        let cnt = 1000usize;
        if let Some(pb) = progress_bar
            && idx % cnt == 0
        {
            pb.tick();
            pb.inc(cnt as u64);
        }
    }
    results
}

pub fn render_svg_line_templates<'a>(
    lines: &'a [LineLayout],
    render_fn: fn(TemplateLine<'a>) -> Rendered,
    progress_bar: Option<&ProgressBar>,
) -> Vec<Rendered> {
    let mut results: Vec<Rendered> = Vec::with_capacity(lines.len());

    for (idx, line) in lines.iter().enumerate() {
        let rendered = {
            let tl = TemplateLine::new(line);
            render_fn(tl)
        };

        results.push(rendered);
        let cnt = 1000usize;
        if let Some(pb) = progress_bar
            && idx % cnt == 0
        {
            pb.tick();
            pb.inc(cnt as u64);
        }
    }
    results
}
