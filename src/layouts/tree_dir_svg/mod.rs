use std::io::BufReader;

use ego_tree::{self, NodeId};
use indicatif::ProgressBar;
use xml::reader::{EventReader, XmlEvent};

use crate::models::tree::Tree;
use crate::templates::askama::tree_dir_svg::plain::Rendered;

pub struct NodeLayout {
    pub node_id: NodeId,
    pub left_top: (u32, u32), //x, y
    pub width_height: (u32, u32),
}

#[derive(Clone, Debug)]
pub struct HorizontalLine {
    pub node_to: NodeId,
    pub left_top: (u32, u32),
    pub width_height: (u32, u32),
}

#[derive(Clone, Debug)]
pub struct VerticalLine {
    pub node_from: NodeId,
    pub left_top: (u32, u32),
    pub width_height: (u32, u32),
}

pub enum LineLayout {
    Horizontal(HorizontalLine),
    Vertical(VerticalLine),
}

impl LineLayout {
    pub fn left_top(&self) -> &(u32, u32) {
        match self {
            Self::Horizontal(h) => &h.left_top,
            Self::Vertical(v) => &v.left_top,
        }
    }

    pub fn width_height(&self) -> &(u32, u32) {
        match self {
            Self::Horizontal(h) => &h.width_height,
            Self::Vertical(v) => &v.width_height,
        }
    }
}

///Parse enough svg to extract width and height
pub fn get_svg_width_height(svg: &str) -> Result<(u32, u32), String> {
    let parser = EventReader::new(BufReader::new(svg.as_bytes()));
    for e in parser {
        match e {
            Ok(XmlEvent::StartElement {
                name: _, attributes, ..
            }) => {
                let mut w: Option<u32> = None;
                let mut h: Option<u32> = None;
                for attr in &attributes {
                    if attr.name.local_name == "width" {
                        if attr.value.ends_with("mm") {
                            w = Some(
                                attr.value[0..attr.value.len() - 2]
                                    .parse::<u32>()
                                    .map_err(|e| e.to_string())?,
                            );
                        }
                    };
                    if attr.name.local_name == "height" {
                        if attr.value.ends_with("mm") {
                            h = Some(
                                attr.value[0..attr.value.len() - 2]
                                    .parse::<u32>()
                                    .map_err(|e| e.to_string())?,
                            );
                        }
                    };
                }
                if let (Some(width), Some(height)) = (w, h) {
                    return Ok((width, height));
                }
            }
            Err(e) => return Err(e.to_string()),
            _ => {}
        }
    }
    Err(format!(
        "SVG parser faild to extract image width and height: {}",
        svg
    ))
}

pub fn layout_dirtree_nodes_and_lines_svg(
    tree: &Tree,
    rendered_templates: &[Rendered],
    progress_bar: Option<&ProgressBar>,
) -> Result<(Vec<NodeLayout>, Vec<LineLayout>, (u32, u32)), String> {
    //                                        width, height
    let spacing = 1u32; //mm, space between 
    let horizontal_step = 10u32; //mm
    let horizontal_line_height_mm = 1u32;
    let vertical_line_width_mm = 1u32;

    let mut x: u32 = spacing; //outer image border
    let mut y: u32 = spacing; //outer image border
    let mut max_width = spacing;
    let mut add_spacing = false; // add spacing between nodes starting from second one

    let root = tree.tree.root();
    let mut vertical_lines: Vec<Option<VerticalLine>> = vec![];
    let mut level = 0u32;

    let mut result_node_layouts = vec![];
    let mut result_line_layouts: Vec<LineLayout> = vec![];
    let mut prev_node = root;

    for (idx, node) in tree.tree.nodes().enumerate() {
        if node == root {
            continue;
        };
        let prev_level = level;

        level = node.ancestors().count().try_into().unwrap(); //includes root
        if add_spacing {
            y += spacing;
        } else {
            add_spacing = true;
        };

        let svg = match rendered_templates[idx - 1] {
            Rendered::SVG(ref svg) => svg, //_ => return Err(format!("SVG rendered did not expect non-svg template {:?} for node {}",rendered_templates[idx-1], node.value() ))
        };

        let (width, height) = get_svg_width_height(&svg)?;

        x = spacing + (level * horizontal_step) + ((level - 1) / 2) * spacing + spacing;
        //last spacing added to have space between line and node

        result_node_layouts.push(NodeLayout {
            node_id: node.id(),
            left_top: (x, y),
            width_height: (width, height),
        });

        //update line sizes
        if level > prev_level {
            vertical_lines.push(Some(VerticalLine {
                node_from: prev_node.id(),
                left_top: (x - spacing - horizontal_step / 2 - 0, y),
                width_height: (vertical_line_width_mm, height / 2),
            }));
        } else if prev_level > level {
            for level_id in level..prev_level {
                if let Some(ref vl) = vertical_lines[level_id as usize] {
                    result_line_layouts.push(LineLayout::Vertical(vl.clone()))
                }
            }
            vertical_lines.truncate(level as usize);
            let last_line = vertical_lines.last_mut().unwrap().as_mut().unwrap();
            last_line.width_height.1 = y - last_line.left_top.1 + height / 2;
        } else {
            //same
            let last_line = vertical_lines.last_mut().unwrap().as_mut().unwrap();
            last_line.width_height.1 = y - last_line.left_top.1 + height / 2;
        };

        let last_line = vertical_lines.last().unwrap().as_ref().unwrap();
        result_line_layouts.push(LineLayout::Horizontal(HorizontalLine {
            node_to: node.id(),
            left_top: (
                last_line.left_top.0,
                last_line.left_top.1 + last_line.width_height.1,
            ),
            width_height: (
                x - spacing - last_line.left_top.0,
                horizontal_line_height_mm,
            ),
        }));

        y += height;
        max_width = std::cmp::max(max_width, x + width + spacing);
        prev_node = node;
        if let Some(pb) = progress_bar
            && idx % 1000 == 0
        {
            pb.inc(1000);
            pb.tick();
        }
    }

    for opt_vl in vertical_lines {
        if let Some(vl) = opt_vl {
            result_line_layouts.push(LineLayout::Vertical(vl));
        }
    }

    Ok((
        result_node_layouts,
        result_line_layouts,
        (max_width, y + spacing),
    ))
}
