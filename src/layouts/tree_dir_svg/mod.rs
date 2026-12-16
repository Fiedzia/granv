use std::collections::HashMap;
use std::io::BufReader;
use std::str::FromStr;

use bumpalo::Bump;
use ego_tree::{self, NodeId};
use indicatif::ProgressBar;
use itertools::Itertools;
use xml::reader::{EventReader, XmlEvent};

use crate::models::tree::Tree;
use crate::templates::askama::tree_dir_svg::plain::Rendered;

//Graphviz arrow shape modifiers
//note that Graphviz supports chaining them together, we do not support that atm

#[derive(Clone, Debug)]
pub enum GraphvizArrowModifier {
    O,
    R,
    L,
    OR,
    OL,
}

#[derive(Clone, Debug)]
pub enum GraphvizArrowModifierRL {
    R,
    L,
}

#[derive(Clone, Debug)]
pub enum GraphvizArrowModifierO {
    O,
}

#[derive(Clone, Debug)]
pub enum GraphvizArrow {
    Box(Option<GraphvizArrowModifier>),
    Crow(Option<GraphvizArrowModifierRL>),
    Curve(Option<GraphvizArrowModifierRL>),
    Diamond(Option<GraphvizArrowModifier>),
    Dot(Option<GraphvizArrowModifierO>),
    Icurve(Option<GraphvizArrowModifierRL>),
    Inv(Option<GraphvizArrowModifier>),
    None,
    Normal(Option<GraphvizArrowModifier>),
    Tee(Option<GraphvizArrowModifierRL>),
    Vee(Option<GraphvizArrowModifierRL>),
}

impl FromStr for GraphvizArrow {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "box" => Ok(Self::Box(None)),
            "obox" => Ok(Self::Box(Some(GraphvizArrowModifier::O))),
            "rbox" => Ok(Self::Box(Some(GraphvizArrowModifier::R))),
            "lbox" => Ok(Self::Box(Some(GraphvizArrowModifier::L))),
            "orbox" => Ok(Self::Box(Some(GraphvizArrowModifier::OR))),
            "olbox" => Ok(Self::Box(Some(GraphvizArrowModifier::OL))),
            "crow" => Ok(Self::Crow(None)),
            "rcrow" => Ok(Self::Crow(Some(GraphvizArrowModifierRL::R))),
            "lcrow" => Ok(Self::Crow(Some(GraphvizArrowModifierRL::L))),
            "curve" => Ok(Self::Curve(None)),
            "rcurve" => Ok(Self::Curve(Some(GraphvizArrowModifierRL::R))),
            "lcurve" => Ok(Self::Curve(Some(GraphvizArrowModifierRL::L))),
            "diamond" => Ok(Self::Diamond(None)),
            "odiamond" => Ok(Self::Diamond(Some(GraphvizArrowModifier::O))),
            "rdiamond" => Ok(Self::Diamond(Some(GraphvizArrowModifier::R))),
            "ldiamond" => Ok(Self::Diamond(Some(GraphvizArrowModifier::L))),
            "ordiamond" => Ok(Self::Diamond(Some(GraphvizArrowModifier::OR))),
            "oldiamond" => Ok(Self::Diamond(Some(GraphvizArrowModifier::OL))),
            "dot" => Ok(Self::Dot(None)),
            "odot" => Ok(Self::Dot(Some(GraphvizArrowModifierO::O))),
            "icurve" => Ok(Self::Icurve(None)),
            "ricurve" => Ok(Self::Icurve(Some(GraphvizArrowModifierRL::R))),
            "licurve" => Ok(Self::Icurve(Some(GraphvizArrowModifierRL::L))),
            "inv" => Ok(Self::Inv(None)),
            "none" => Ok(Self::None),
            "normal" | "" => Ok(Self::Normal(None)),
            "onormal" => Ok(Self::Normal(Some(GraphvizArrowModifier::O))),
            "rnormal" => Ok(Self::Normal(Some(GraphvizArrowModifier::R))),
            "lnormal" => Ok(Self::Normal(Some(GraphvizArrowModifier::L))),
            "ornormal" => Ok(Self::Normal(Some(GraphvizArrowModifier::OR))),
            "olnormal" => Ok(Self::Normal(Some(GraphvizArrowModifier::OL))),
            "tee" => Ok(Self::Tee(None)),
            "rtee" => Ok(Self::Tee(Some(GraphvizArrowModifierRL::R))),
            "ltee" => Ok(Self::Tee(Some(GraphvizArrowModifierRL::L))),
            "vee" => Ok(Self::Vee(None)),
            "rvee" => Ok(Self::Vee(Some(GraphvizArrowModifierRL::R))),
            "lvee" => Ok(Self::Vee(Some(GraphvizArrowModifierRL::L))),

            _ => Err("unsupported arrow type".into()),
        }
    }
}

impl GraphvizArrow {
    pub fn marker_name(&self) -> String {
        self.into()
    }
}

impl From<&GraphvizArrow> for String {
    fn from(ga: &GraphvizArrow) -> Self {
        match ga {
            GraphvizArrow::Box(None) => "box".to_string(),
            GraphvizArrow::Box(Some(GraphvizArrowModifier::O)) => "obox".to_string(),
            GraphvizArrow::Box(Some(GraphvizArrowModifier::R)) => "rbox".to_string(),
            GraphvizArrow::Box(Some(GraphvizArrowModifier::L)) => "lbox".to_string(),
            GraphvizArrow::Box(Some(GraphvizArrowModifier::OR)) => "orbox".to_string(),
            GraphvizArrow::Box(Some(GraphvizArrowModifier::OL)) => "olbox".to_string(),
            GraphvizArrow::Crow(None) => "crow".to_string(),
            GraphvizArrow::Crow(Some(GraphvizArrowModifierRL::R)) => "rcrow".to_string(),
            GraphvizArrow::Crow(Some(GraphvizArrowModifierRL::L)) => "lcrow".to_string(),
            GraphvizArrow::Curve(None) => "curve".to_string(),
            GraphvizArrow::Curve(Some(GraphvizArrowModifierRL::R)) => "rcurve".to_string(),
            GraphvizArrow::Curve(Some(GraphvizArrowModifierRL::L)) => "lcurve".to_string(),
            GraphvizArrow::Diamond(None) => "diamond".to_string(),
            GraphvizArrow::Diamond(Some(GraphvizArrowModifier::O)) => "odiamond".to_string(),
            GraphvizArrow::Diamond(Some(GraphvizArrowModifier::R)) => "rdiamond".to_string(),
            GraphvizArrow::Diamond(Some(GraphvizArrowModifier::L)) => "ldiamond".to_string(),
            GraphvizArrow::Diamond(Some(GraphvizArrowModifier::OR)) => "ordiamond".to_string(),
            GraphvizArrow::Diamond(Some(GraphvizArrowModifier::OL)) => "oldiamond".to_string(),
            GraphvizArrow::Dot(None) => "dot".to_string(),
            GraphvizArrow::Dot(Some(GraphvizArrowModifierO::O)) => "odot".to_string(),
            GraphvizArrow::Icurve(None) => "icurve".to_string(),
            GraphvizArrow::Icurve(Some(GraphvizArrowModifierRL::R)) => "ricurve".to_string(),
            GraphvizArrow::Icurve(Some(GraphvizArrowModifierRL::L)) => "licurve".to_string(),
            GraphvizArrow::Inv(None) => "inv".to_string(),
            GraphvizArrow::None => "none".to_string(),
            GraphvizArrow::Normal(None) => "normal".to_string(),
            GraphvizArrow::Normal(Some(GraphvizArrowModifier::O)) => "onormal".to_string(),
            GraphvizArrow::Normal(Some(GraphvizArrowModifier::R)) => "rnormal".to_string(),
            GraphvizArrow::Normal(Some(GraphvizArrowModifier::L)) => "lnormal".to_string(),
            GraphvizArrow::Normal(Some(GraphvizArrowModifier::OR)) => "ornormal".to_string(),
            GraphvizArrow::Normal(Some(GraphvizArrowModifier::OL)) => "olnormal".to_string(),
            GraphvizArrow::Tee(None) => "tee".to_string(),
            GraphvizArrow::Tee(Some(GraphvizArrowModifierRL::R)) => "rtee".to_string(),
            GraphvizArrow::Tee(Some(GraphvizArrowModifierRL::L)) => "ltee".to_string(),
            GraphvizArrow::Vee(None) => "vee".to_string(),
            GraphvizArrow::Vee(Some(GraphvizArrowModifierRL::R)) => "rvee".to_string(),
            GraphvizArrow::Vee(Some(GraphvizArrowModifierRL::L)) => "lvee".to_string(),

            _ => "".into(),
        }
    }
}

#[derive(Debug)]
pub struct NodeLayout {
    pub node_id: NodeId,
    pub left_top: (f32, f32), //x, y
    pub width_height: (f32, f32),
}

#[derive(Clone, Debug)]
pub struct HorizontalLine {
    pub node_to: NodeId,
    pub left_top: (f32, f32),
    pub width_height: (f32, f32),
    pub arrow: Option<GraphvizArrow>,
}

impl HorizontalLine {
    pub fn has_marker(&self) -> bool {
        match self.arrow {
            Some(GraphvizArrow::None) => false,
            None => false,
            _ => true,
        }
    }

    pub fn marker_name(&self) -> String {
        match self.arrow {
            Some(GraphvizArrow::None) => "".to_string(),
            None => "".to_string(),
            Some(ref ga) => ga.into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct VerticalLine {
    pub node_from: NodeId,
    pub left_top: (f32, f32),
    pub width_height: (f32, f32),
    pub arrow: Option<GraphvizArrow>,
}

impl VerticalLine {
    pub fn has_marker(&self) -> bool {
        match self.arrow {
            Some(GraphvizArrow::None) => false,
            None => false,
            _ => true,
        }
    }

    pub fn marker_name(&self) -> String {
        match self.arrow {
            Some(GraphvizArrow::None) => "".to_string(),
            None => "".to_string(),
            Some(ref ga) => ga.into(),
        }
    }
}

pub enum LineLayout {
    Horizontal(HorizontalLine),
    Vertical(VerticalLine),
}

impl LineLayout {
    pub fn left_top(&self) -> &(f32, f32) {
        match self {
            Self::Horizontal(h) => &h.left_top,
            Self::Vertical(v) => &v.left_top,
        }
    }

    pub fn width_height(&self) -> &(f32, f32) {
        match self {
            Self::Horizontal(h) => &h.width_height,
            Self::Vertical(v) => &v.width_height,
        }
    }
}

///Parse enough svg to extract width and height
pub fn get_svg_width_height(svg: &str) -> Result<(f32, f32), String> {
    let parser = EventReader::new(BufReader::new(svg.as_bytes()));
    for e in parser {
        match e {
            Ok(XmlEvent::StartElement {
                name: _,
                attributes,
                ..
            }) => {
                let mut w: Option<f32> = None;
                let mut h: Option<f32> = None;
                for attr in &attributes {
                    if attr.name.local_name == "width" {
                        if attr.value.ends_with("mm") {
                            w = Some(
                                attr.value[0..attr.value.len() - 2]
                                    .parse::<f32>()
                                    .map_err(|e| e.to_string())?,
                            );
                        }
                    };
                    if attr.name.local_name == "height" {
                        if attr.value.ends_with("mm") {
                            h = Some(
                                attr.value[0..attr.value.len() - 2]
                                    .parse::<f32>()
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

/// Typical directory tree layout where every node is rendered below previous one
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
) -> Result<(Vec<NodeLayout>, Vec<LineLayout>, (f32, f32)), String> {
    //                                        width, height
    let spacing = 1f32; //mm, space between 
    let horizontal_step = 10f32; //mm
    let horizontal_line_height_mm = 1f32;
    let vertical_line_width_mm = 1f32;

    let mut x: f32 = spacing; //outer image border
    let mut y: f32 = spacing; //outer image border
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

        x = spacing
            + (level as f32 * horizontal_step)
            + ((level - 1) as f32 / 2f32) * spacing
            + spacing;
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
                left_top: (x - spacing - horizontal_step / 2f32, y),
                width_height: (vertical_line_width_mm, height / 2f32),
                arrow: None,
            }));
        } else if prev_level > level {
            for level_id in level..prev_level {
                if let Some(ref vl) = vertical_lines[level_id as usize] {
                    result_line_layouts.push(LineLayout::Vertical(vl.clone()))
                }
            }
            vertical_lines.truncate(level as usize);
            let last_line = vertical_lines.last_mut().unwrap().as_mut().unwrap();
            last_line.width_height.1 = y - last_line.left_top.1 + height / 2f32;
        } else {
            //same
            let last_line = vertical_lines.last_mut().unwrap().as_mut().unwrap();
            last_line.width_height.1 = y - last_line.left_top.1 + height / 2f32;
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
            arrow: Some(GraphvizArrow::Normal(None)),
        }));

        y += height;
        max_width = max_width.max(x + width + spacing);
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
    width: f32,
    height: f32,
    children: u32,
    width_total: f32,
    block_left: f32,
    left: f32,
    top: f32,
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
) -> Result<(Vec<NodeLayout>, Vec<LineLayout>, (f32, f32)), String> {
    //                                        width, height
    let spacing = 1f32; //mm, space between 
    let node_horizontal_spacing = 1f32;
    let node_vertical_spacing = 10f32; //5mm/line/5mm
    let line_width_height_mm = 1f32;

    //SVG lines are rendered in a container with width/height (for horizontal or vertical line) set to 1mm
    //however to fit arrowheads, the actual line is rendered in the middle of the container.
    //Therefore 1mm wide container with vertical line with stroke=0.1mm (the actual line width)
    //placed at x=10mm will draw line starting at 10.45mm (10mm + (1.0mm - 0.1mm)/2.0) to 10.55mm.
    let line_stroke_size_mm: f32 = 0.1;
    let line_offset: f32 = line_width_height_mm / 2f32;

    //all nodes at the same level start at the same y, but may have different heights.
    //we need to calculate the largest size to know where to draw everything below
    let mut max_height_per_level: Vec<f32> = vec![0f32; (tree.max_level + 1) as usize];

    let root = tree.tree.root();

    //let mut node_id_data: HashMap<NodeId, NodeData> = HashMap::new();
    let arena = Bump::new();
    let mut node_id_data = Vec::new_in(&arena);
    for (idx, node) in tree.tree.nodes().enumerate() {
        if node == root {
            node_id_data.push(NodeData {
                width: 0f32,
                height: 0f32,
                children: 0,
                width_total: 0f32,
                block_left: spacing,
                left: 0f32,
                top: spacing,
            });

            continue;
        };
        let svg = match rendered_templates[idx - 1] {
            Rendered::SVG(ref svg) => svg, //_ => return Err(format!("SVG rendered did not expect non-svg template {:?} for node {}",rendered_templates[idx-1], node.value() ))
        };

        let (width, height) = get_svg_width_height(&svg)?;
        node_id_data.push(NodeData {
            width,
            height,
            children: 0u32,
            width_total: 0f32,
            block_left: 0f32,
            left: 0f32,
            top: 0f32,
        });
    }

    for (level, node_id) in tree.bottom_up_iter_with_level() {
        if *node_id == root.id() {
            continue;
        }

        {
            let node_data = node_id_data.get_mut(node_id.to_index()).unwrap();
            node_data.width_total = node_data.width_total
                + (if node_data.children > 0 {
                    (node_data.children - 1) as f32
                } else {
                    0f32
                }) * node_horizontal_spacing;
        }

        let node_data = node_id_data.get(node_id.to_index()).unwrap().clone();

        max_height_per_level[level as usize] =
            node_data.height.max(max_height_per_level[level as usize]);

        let parent = tree.tree.get(*node_id).unwrap().parent().unwrap();
        let parent_data = node_id_data.get_mut(parent.id().to_index()).unwrap();
        parent_data.width_total += node_data.width.max(node_data.width_total);
        parent_data.children += 1;
    }

    let mut result_node_layouts = vec![];
    let mut result_line_layouts: Vec<LineLayout> = vec![];

    let mut x = spacing;
    let mut y = spacing;

    for (level, node_ids) in &tree.top_down_iter_with_level().chunk_by(|a| a.0) {
        x = spacing;

        for (_, node_id) in node_ids {
            let node_data = node_id_data.get(node_id.to_index()).unwrap();
            let children_sibling_space = if node_data.children > 0
                && node_data.width
                    > (node_data.width_total - spacing * (node_data.children - 1) as f32)
            {
                (node_data.width - node_data.width_total
                    + spacing * (node_data.children - 1) as f32)
                    / (node_data.children + 1) as f32
            } else {
                0f32
            };
            let mut child_left = node_data.block_left;

            let node = tree.tree.get(*node_id).unwrap();
            let node_child_cnt = node_data.children;
            let node_height = node_data.height;

            for child in node.children() {
                let child_data = node_id_data.get_mut(child.id().to_index()).unwrap();
                let child_centered_over = child_data.width.max(child_data.width_total);
                child_data.block_left += child_left;
                if children_sibling_space > 0f32 {
                    child_data.left = child_left
                        + children_sibling_space
                        + (child_centered_over - child_data.width) / 2f32;
                    child_left += child_centered_over + children_sibling_space;
                } else {
                    child_data.left = child_left + (child_centered_over - child_data.width) / 2f32;
                    child_left += child_centered_over + spacing;
                };

                //draw lines
                match node_child_cnt {
                    0 => {}
                    1 => {
                        //one node centered over single another one, draw one long vertical line
                        if *node_id != root.id() {
                            result_line_layouts.push(LineLayout::Vertical(VerticalLine {
                                node_from: *node_id,
                                left_top: (
                                    child_data.left + child_data.width / 2f32
                                        - line_stroke_size_mm / 2f32,
                                    y + node_height,
                                ),
                                width_height: (
                                    line_width_height_mm,
                                    node_vertical_spacing
                                        + (max_height_per_level[level as usize] - node_height),
                                ),
                                arrow: Some(GraphvizArrow::Normal(None)),
                            }));
                        }
                    }
                    //draw lower part of vertical line over every child
                    _ => {
                        result_line_layouts.push(LineLayout::Vertical(VerticalLine {
                            node_from: *node_id,
                            left_top: (
                                child_data.left + child_data.width / 2f32 - line_offset,
                                y + node_height + node_vertical_spacing / 2f32,
                            ),
                            width_height: (line_width_height_mm, node_vertical_spacing / 2f32),
                            arrow: Some(GraphvizArrow::Normal(None)),
                        }));
                    }
                }
            }
            //dtaw horizontal line over children
            match node_child_cnt {
                0 => {}
                1 => {}
                _ => {
                    let first_child = node.first_child().unwrap();
                    let last_child = node.last_child().unwrap();
                    let first_child_data = node_id_data.get(first_child.id().to_index()).unwrap();
                    let last_child_data = node_id_data.get(last_child.id().to_index()).unwrap();
                    let node_data = node_id_data.get(node_id.to_index()).unwrap();
                    result_line_layouts.push(LineLayout::Horizontal(HorizontalLine {
                        node_to: node.id(),
                        left_top: (
                            first_child_data.left + first_child_data.width / 2f32
                                - line_stroke_size_mm,
                            y + node_height + node_vertical_spacing / 2f32 - line_offset,
                        ),
                        width_height: (
                            last_child_data.left + last_child_data.width / 2f32
                                - (first_child_data.left + first_child_data.width / 2f32)
                                + line_stroke_size_mm,
                            line_width_height_mm,
                        ),
                        arrow: None,
                    }));
                    //draw upper part of vertical line over horizontal one
                    result_line_layouts.push(LineLayout::Vertical(VerticalLine {
                        node_from: node.id(),
                        left_top: (
                            node_data.left + node_data.width / 2f32 - line_offset,
                            y + node_height,
                        ),
                        width_height: (line_width_height_mm, node_vertical_spacing / 2f32),
                        arrow: None,
                    }));
                }
            }
            if *node_id == root.id() {
                if root.children().count() > 1 {
                    y += node_vertical_spacing;
                }
                continue;
            }

            let node_data = node_id_data.get_mut(node_id.to_index()).unwrap();

            node_data.top = y;
            //draw the node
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
        let most_left_child_data = node_id_data
            .get(root.first_child().unwrap().id().to_index())
            .unwrap();
        let most_right_child_data = node_id_data
            .get(root.last_child().unwrap().id().to_index())
            .unwrap();
        result_line_layouts.push(LineLayout::Horizontal(HorizontalLine {
            node_to: root.id(),
            left_top: (
                most_left_child_data.left + most_left_child_data.width / 2f32,
                spacing + node_vertical_spacing / 2f32,
            ),
            width_height: (
                most_right_child_data.left + most_right_child_data.width / 2f32
                    - (most_left_child_data.left + most_left_child_data.width / 2f32),
                line_width_height_mm,
            ),
            arrow: None,
        }));
        for child_node in root.children() {
            let node_data = node_id_data.get(child_node.id().to_index()).unwrap();

            result_line_layouts.push(LineLayout::Vertical(VerticalLine {
                node_from: child_node.id(),
                left_top: (
                    node_data.left + node_data.width / 2f32,
                    spacing + node_vertical_spacing / 2f32,
                ),
                width_height: (line_width_height_mm, spacing + node_vertical_spacing / 2f32),
                arrow: Some(GraphvizArrow::Normal(None)),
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
