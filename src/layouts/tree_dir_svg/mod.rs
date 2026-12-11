use std::collections::HashMap;
use std::io::BufReader;

use ego_tree::{self, NodeId};
use indicatif::ProgressBar;
use itertools::Itertools;
use xml::reader::{EventReader, XmlEvent};

use crate::models::tree::Tree;
use crate::templates::askama::tree_dir_svg::plain::Rendered;

#[derive(Debug)]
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
                name: _,
                attributes,
                ..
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

/// Typical directory tree layout where every node is rendered below previous
/// and children expand left-to-right
/// ```
/// - A
///   |-B
///     |-C
///     |-D
/// ```
pub fn layout_tree_dir_svg_classic_nodes_and_lines(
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

#[derive(Clone, Debug)]
struct NodeData {
    width: u32,
    height: u32,
    children: u32,
    width_total: u32,
    block_left: u32,
    left: u32,
    top: u32,
}

/// Top-down layout, typical for organisational hierarchies
/// Nodes are rendered top-down, centered above children
/// ```
///      A
///      |
///   -------
///   |     |
///   B     C
/// ```
/// This layout starts size calculation from the botton,
/// finding width of each tree leave. Then each parent width is set to
/// sum of direct children widths + (number_of_children - 1) * space_between_nodes
/// so in this example if B and C width is 100mm and node space is 10mm,
/// than A is centered over (100 + 10 + 100) = 210mm.
pub fn layout_tree_dir_svg_topdown_nodes_and_lines(
    tree: &Tree,
    rendered_templates: &[Rendered],
    progress_bar: Option<&ProgressBar>,
) -> Result<(Vec<NodeLayout>, Vec<LineLayout>, (u32, u32)), String> {
    //                                        width, height
    let spacing = 1u32; //mm, space between 
    let node_horizontal_spacing = 1u32;
    let node_vertical_spacing = 10u32; //5mm/line/5mm
    let horizontal_line_height_mm = 1u32;
    let vertical_line_width_mm = 1u32;

    //find leaves
    let mut max_height_per_level: Vec<u32> = vec![0; (tree.max_level + 1) as usize];
    max_height_per_level.fill(0);

    let root = tree.tree.root();

    let mut node_id_data: HashMap<NodeId, NodeData> = HashMap::new();
    for (idx, node) in tree.tree.nodes().enumerate() {
        if node == root {
            node_id_data.insert(
                node.id(),
                NodeData {
                    width: 0,
                    height: 0,
                    children: 0,
                    width_total: 0,
                    block_left: spacing,
                    left: 0,
                    top: spacing,
                },
            );

            continue;
        };
        let svg = match rendered_templates[idx - 1] {
            Rendered::SVG(ref svg) => svg, //_ => return Err(format!("SVG rendered did not expect non-svg template {:?} for node {}",rendered_templates[idx-1], node.value() ))
        };

        let (width, height) = get_svg_width_height(&svg)?;
        node_id_data.insert(
            node.id(),
            NodeData {
                width,
                height,
                children: 0u32,
                width_total: 0u32,
                block_left: 0u32,
                left: 0,
                top: 0,
            },
        );
    }

    for (level, node_id) in tree.bottom_up_iter_with_level() {
        if *node_id == root.id() {
            //let node_data = node_id_data.get_mut(node_id).unwrap();
            //node_data.width_total = node_data.width + ( if node_data.children > 0 { node_data.children - 1} else { 0 }) * node_horizontal_spacing;
            continue;
        }

        {
            let node_data = node_id_data.get_mut(node_id).unwrap();
            node_data.width_total = node_data.width_total
                + (if node_data.children > 0 {
                    node_data.children - 1
                } else {
                    0
                }) * node_horizontal_spacing;
        }

        let node_data = node_id_data.get(node_id).unwrap().clone();

        max_height_per_level[level as usize] =
            std::cmp::max(node_data.height, max_height_per_level[level as usize]);

        let parent = tree.tree.get(*node_id).unwrap().parent().unwrap();
        let parent_data = node_id_data.get_mut(&parent.id()).unwrap();
        parent_data.width_total += std::cmp::max(node_data.width, node_data.width_total);
        parent_data.children += 1;
    }

    let mut result_node_layouts = vec![];
    let mut result_line_layouts: Vec<LineLayout> = vec![];

    let mut x = spacing;
    let mut y = spacing;
    //if root.children().count() > 1 {
    //     y += node_vertical_spacing + spacing;
    //}
    for (level, node_ids) in &tree.top_down_iter_with_level().chunk_by(|a| a.0) {
        x = spacing;

        for (_, node_id) in node_ids {
            let node_data = node_id_data.get(node_id).unwrap();
            let children_sibling_space = if node_data.children > 0
                && node_data.width > (node_data.width_total - spacing * (node_data.children - 1))
            {
                (node_data.width - node_data.width_total + spacing * (node_data.children - 1))
                    / (node_data.children + 1)
            } else {
                0u32
            };
            let mut child_left = node_data.block_left;

            let node = tree.tree.get(*node_id).unwrap();
            //draw lines
            let node_child_cnt = node_data.children;
            let node_height = node_data.height;

            for child in node.children() {
                let child_data = node_id_data.get_mut(&child.id()).unwrap();
                let child_centered_over = std::cmp::max(child_data.width, child_data.width_total);
                child_data.block_left += child_left;
                if children_sibling_space > 0 {
                    child_data.left = child_left
                        + children_sibling_space
                        + (child_centered_over - child_data.width) / 2;
                    child_left += child_centered_over + children_sibling_space;
                } else {
                    child_data.left =
                        child_left + (child_centered_over - child_data.width) / 2 + spacing;
                    child_left += child_centered_over + spacing;
                };
                //draw lines
                match node_child_cnt {
                    0 => {}
                    1 => {
                        if *node_id != root.id() {
                            result_line_layouts.push(LineLayout::Vertical(VerticalLine {
                                node_from: *node_id,
                                left_top: (child_data.left + child_data.width / 2, y + node_height),
                                width_height: (
                                    vertical_line_width_mm,
                                    node_vertical_spacing
                                        + (max_height_per_level[level as usize] - node_height),
                                ),
                            }));
                        }
                    }
                    _ => {
                        result_line_layouts.push(LineLayout::Vertical(VerticalLine {
                            node_from: *node_id,
                            left_top: (
                                child_data.left + child_data.width / 2,
                                y + node_height + node_vertical_spacing / 2,
                            ),
                            width_height: (vertical_line_width_mm, node_vertical_spacing / 2),
                        }));
                    }
                }
            }

            match node_child_cnt {
                0 => {}
                1 => {}
                _ => {
                    let first_child = node.first_child().unwrap();
                    let last_child = node.last_child().unwrap();
                    let first_child_data = node_id_data.get(&first_child.id()).unwrap();
                    let last_child_data = node_id_data.get(&last_child.id()).unwrap();
                    let node_data = node_id_data.get(node_id).unwrap();
                    result_line_layouts.push(LineLayout::Horizontal(HorizontalLine {
                        node_to: node.id(),
                        left_top: (
                            first_child_data.left + first_child_data.width / 2,
                            y + node_height + node_vertical_spacing / 2,
                        ),
                        width_height: (
                            last_child_data.left + last_child_data.width / 2
                                - (first_child_data.left + first_child_data.width / 2),
                            horizontal_line_height_mm,
                        ),
                    }));

                    result_line_layouts.push(LineLayout::Vertical(VerticalLine {
                        node_from: node.id(),
                        left_top: (node_data.left + node_data.width / 2, y + node_height),
                        width_height: (vertical_line_width_mm, node_vertical_spacing / 2),
                    }));
                }
            }
            if *node_id == root.id() {
                if root.children().count() > 1 {
                    y += node_vertical_spacing;
                }
                continue;
            }

            let node_data = node_id_data.get_mut(node_id).unwrap();

            node_data.top = y;
            result_node_layouts.push(NodeLayout {
                node_id: *node_id,
                left_top: (node_data.left, node_data.top),
                width_height: (node_data.width, node_data.height),
            });
        }
        if level > 0 {
            y += max_height_per_level[level as usize] + node_vertical_spacing;
        }
    }

    //draw lines at the top if there are several top nodes
    if root.children().count() > 10 {
        let most_left_child_data = node_id_data.get(&root.first_child().unwrap().id()).unwrap();
        let most_right_child_data = node_id_data.get(&root.last_child().unwrap().id()).unwrap();
        result_line_layouts.push(LineLayout::Horizontal(HorizontalLine {
            node_to: root.id(),
            left_top: (
                most_left_child_data.left + most_left_child_data.width / 2,
                spacing + node_vertical_spacing / 2,
            ),
            width_height: (
                most_right_child_data.left + most_right_child_data.width / 2
                    - (most_left_child_data.left + most_left_child_data.width / 2),
                horizontal_line_height_mm,
            ),
        }));
        for child_node in root.children() {
            let node_data = node_id_data.get(&child_node.id()).unwrap();

            result_line_layouts.push(LineLayout::Vertical(VerticalLine {
                node_from: child_node.id(),
                left_top: (
                    node_data.left + node_data.width / 2,
                    spacing + node_vertical_spacing / 2,
                ),
                width_height: (vertical_line_width_mm, spacing + node_vertical_spacing / 2),
            }));
        }
    };

    result_node_layouts.sort_by(|a, b| a.node_id.cmp(&b.node_id));

    Ok((
        result_node_layouts,
        result_line_layouts,
        (x + spacing, y + spacing),
    ))
}
