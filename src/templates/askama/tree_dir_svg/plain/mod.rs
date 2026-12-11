use askama::Template;

use crate::commands::definitions::template::plain::TemplatePlainCommand;
use crate::layouts::tree_dir_svg::LineLayout;
use crate::models::tree::{TemplateLine, TemplateNode};

#[derive(Debug)]
pub enum Rendered {
    //Text(String), //text
    SVG(String), //svg
}

pub trait RenderNodeSVG<'a>
where
    Self: ToString + Sized,
{
    fn new(
        node: TemplateNode<'a>,
        max_rendered_text_width_mm: u32,
        max_rendered_text_height_mm: u32,
        params: TemplatePlainCommand,
    ) -> Self;

    fn render(
        node: TemplateNode<'a>,
        max_rendered_text_width_mm: u32,
        max_rendered_text_height_mm: u32,
        params: TemplatePlainCommand,
    ) -> Rendered {
        let instance = Self::new(
            node,
            max_rendered_text_width_mm,
            max_rendered_text_height_mm,
            params,
        );
        let result = instance.to_string();
        Rendered::SVG(result)
    }
}

pub trait RenderLineSVG<'a>
where
    Self: ToString + Sized,
{
    fn new(line: TemplateLine<'a>) -> Self;

    fn render(line: TemplateLine<'a>) -> Rendered {
        let instance = Self::new(line);
        let result = instance.to_string();
        Rendered::SVG(result)
    }
}

#[derive(Template)]
#[template(path = "askama/tree/dirtree_node_plain.svg")]
pub struct AskamaTreeDirNodeTemplateSVGPlain<'a> {
    pub node: TemplateNode<'a>,
    pub max_rendered_text_width_mm: u32,
    pub max_rendered_text_height_mm: u32,
    pub params: TemplatePlainCommand,
}

impl<'a> RenderNodeSVG<'a> for AskamaTreeDirNodeTemplateSVGPlain<'a> {
    fn new(
        node: TemplateNode<'a>,
        max_rendered_text_width_mm: u32,
        max_rendered_text_height_mm: u32,
        params: TemplatePlainCommand,
    ) -> Self {
        Self {
            node,
            max_rendered_text_width_mm,
            max_rendered_text_height_mm,
            params,
        }
    }
}

#[derive(Template)]
#[template(path = "askama/tree/dirtree_line_plain.svg")]
pub struct AskamaTreeDirLineTemplateSVGPlain<'a> {
    pub line: TemplateLine<'a>,
}

impl<'a> RenderLineSVG<'a> for AskamaTreeDirLineTemplateSVGPlain<'a> {
    fn new(line: TemplateLine<'a>) -> Self {
        Self { line }
    }
}
