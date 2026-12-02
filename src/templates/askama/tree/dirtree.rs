use askama::Template;
use lasso::Rodeo;

use crate::models::tree::TemplateNode;

#[derive(Debug)]
pub enum Rendered {
    //Text(String), //text
    SVG(String), //svg
}

pub trait RenderSVG<'a>
where
    Self: ToString + Sized,
{
    fn new(
        node: TemplateNode<'a>,
        max_rendered_text_width_mm: u32,
        max_rendered_text_height_mm: u32,
    ) -> Self;

    fn render(
        node: TemplateNode<'a>,
        max_rendered_text_width_mm: u32,
        max_rendered_text_height_mm: u32,
    ) -> Rendered {
        let instance = Self::new(
            node,
            max_rendered_text_width_mm,
            max_rendered_text_height_mm,
        );
        let result = instance.to_string();
        Rendered::SVG(result)
    }
}

#[derive(Template)]
#[template(path = "askama/tree/dirtree.svg")]
pub struct AskamaDirTreeTemplateSVGPlain<'a> {
    pub node: TemplateNode<'a>,
    pub max_rendered_text_width_mm: u32,
    pub max_rendered_text_height_mm: u32,
}

impl<'a> RenderSVG<'a> for AskamaDirTreeTemplateSVGPlain<'a> {
    fn new(
        node: TemplateNode<'a>,
        max_rendered_text_width_mm: u32,
        max_rendered_text_height_mm: u32,
    ) -> Self {
        Self {
            node,
            max_rendered_text_width_mm,
            max_rendered_text_height_mm,
        }
    }
}
