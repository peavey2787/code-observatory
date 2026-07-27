use std::{
    collections::{BTreeMap, HashMap},
    path::PathBuf,
};

use eframe::egui::{Pos2, Rect, Vec2};
use observatory_project_state::{CustomFileCategory, DepthAppearance, RgbColor};

use super::{
    model::{VisualDepthContext, VisualGraph, VisualNode},
    palette,
};

const OUTER_PADDING: f32 = 18.0;
const BAND_PADDING: f32 = 14.0;
const BAND_HEADER_PADDING: f32 = 16.0;
const BAND_LABEL_LINE: f32 = 15.0;
const BAND_DESCRIPTION_LINE: f32 = 14.0;
const HORIZONTAL_GAP: f32 = 16.0;
const VERTICAL_GAP: f32 = 14.0;
const BAND_GAP: f32 = 18.0;
const BRANCH_BAND_WIDTH: f32 = 312.0;
const PREFERRED_NODE_WIDTH: f32 = 264.0;
const MINIMUM_NODE_WIDTH: f32 = 176.0;
const MINIMUM_NODE_HEIGHT: f32 = 82.0;
const LABEL_LINE_HEIGHT: f32 = 16.0;
const DETAIL_LINE_HEIGHT: f32 = 13.0;
const LABEL_CHARACTER_WIDTH: f32 = 8.4;
const DETAIL_CHARACTER_WIDTH: f32 = 7.0;
const LABEL_HORIZONTAL_RESERVE: f32 = 72.0;
const DETAIL_HORIZONTAL_RESERVE: f32 = 30.0;

#[derive(Debug, Clone)]
pub(crate) struct NodeGeometry {
    pub rect: Rect,
    pub label_lines: Vec<String>,
    pub detail_lines: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct DepthBand {
    pub section_id: Option<String>,
    pub depth: usize,
    pub folder_path: Option<PathBuf>,
    pub collapsible_path: Option<PathBuf>,
    pub default_name: String,
    pub terminal: bool,
    pub rect: Rect,
    pub label_lines: Vec<String>,
    pub description_lines: Vec<String>,
    pub color: Option<RgbColor>,
}

#[derive(Debug, Clone)]
pub(crate) struct CanvasLayout {
    pub nodes: HashMap<String, NodeGeometry>,
    pub bands: Vec<DepthBand>,
    pub bounds: Rect,
}

pub(crate) fn build(
    viewport_width: f32,
    graph: &VisualGraph,
    custom_categories: &[CustomFileCategory],
    depth_appearances: &[DepthAppearance],
) -> CanvasLayout {
    if graph.nodes.iter().any(|node| node.section_id.is_some()) {
        build_sectioned(
            viewport_width,
            graph,
            custom_categories,
            depth_appearances,
        )
    } else {
        build_layered(
            viewport_width,
            graph,
            custom_categories,
            depth_appearances,
        )
    }
}

fn build_sectioned(
    viewport_width: f32,
    graph: &VisualGraph,
    custom_categories: &[CustomFileCategory],
    depth_appearances: &[DepthAppearance],
) -> CanvasLayout {
    let contexts = graph
        .depth_contexts
        .iter()
        .map(|context| (context.id.as_str(), context))
        .collect::<HashMap<_, _>>();
    let mut grouped = BTreeMap::<String, Vec<&VisualNode>>::new();
    for node in &graph.nodes {
        let Some(section_id) = node.section_id.as_ref() else {
            continue;
        };
        grouped.entry(section_id.clone()).or_default().push(node);
    }

    let mut rows = BTreeMap::<usize, Vec<PreparedBand>>::new();
    for (section_id, mut nodes) in grouped {
        sort_nodes(&mut nodes, custom_categories);
        let context = contexts.get(section_id.as_str()).copied();
        let depth = context.map_or(1, |context| context.depth);
        rows.entry(depth).or_default().push(prepare_branch_band(
            section_id,
            context,
            depth,
            nodes,
            depth_appearances,
        ));
    }
    for bands in rows.values_mut() {
        bands.sort_by(|left, right| {
            left.folder_path
                .cmp(&right.folder_path)
                .then_with(|| left.section_id.cmp(&right.section_id))
        });
    }

    let mut geometries = HashMap::new();
    let mut bands = Vec::new();
    let mut row_top = OUTER_PADDING;
    let mut maximum_right = viewport_width.max(BRANCH_BAND_WIDTH + OUTER_PADDING * 2.0);
    for prepared_bands in rows.into_values() {
        let row_height = prepared_bands
            .iter()
            .map(|band| band.height)
            .fold(0.0_f32, f32::max);
        let mut band_left = OUTER_PADDING;
        for prepared in prepared_bands {
            place_branch_band(
                prepared,
                band_left,
                row_top,
                &mut geometries,
                &mut bands,
            );
            band_left += BRANCH_BAND_WIDTH + BAND_GAP;
        }
        maximum_right = maximum_right.max(band_left - BAND_GAP + OUTER_PADDING);
        row_top += row_height + BAND_GAP;
    }
    let bottom = (row_top - BAND_GAP + OUTER_PADDING).max(OUTER_PADDING * 2.0);
    CanvasLayout {
        nodes: geometries,
        bands,
        bounds: Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(maximum_right, bottom)),
    }
}

struct PreparedBand {
    section_id: String,
    depth: usize,
    folder_path: Option<PathBuf>,
    default_name: String,
    terminal: bool,
    label_lines: Vec<String>,
    description_lines: Vec<String>,
    color: Option<RgbColor>,
    nodes: Vec<PreparedNode>,
    header_height: f32,
    height: f32,
}

fn prepare_branch_band(
    section_id: String,
    context: Option<&VisualDepthContext>,
    depth: usize,
    nodes: Vec<&VisualNode>,
    depth_appearances: &[DepthAppearance],
) -> PreparedBand {
    let appearance = depth_appearance(depth_appearances, context, depth);
    let default_name = context
        .map(|context| context.default_name.as_str())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("Depth")
        .to_owned();
    let name = appearance
        .map(|appearance| appearance.name.trim())
        .filter(|name| !name.is_empty())
        .unwrap_or(&default_name);
    let header_characters = ((BRANCH_BAND_WIDTH - 56.0) / 7.0).floor() as usize;
    let label_lines = wrap_text(&format!("Depth {depth} · {name}"), header_characters, 3);
    let description = appearance
        .map(|appearance| appearance.description.trim())
        .filter(|description| !description.is_empty())
        .or_else(|| {
            context
                .map(|context| context.default_description.trim())
                .filter(|description| !description.is_empty())
        })
        .unwrap_or_default();
    let description_lines = wrap_text(description, header_characters, 6);
    let header_height = header_height(&label_lines, &description_lines);
    let node_width = BRANCH_BAND_WIDTH - BAND_PADDING * 2.0;
    let nodes = nodes
        .into_iter()
        .map(|node| prepare_node(node, node_width))
        .collect::<Vec<_>>();
    let nodes_height = nodes.iter().map(|node| node.height).sum::<f32>()
        + VERTICAL_GAP * nodes.len().saturating_sub(1) as f32;
    let height = header_height + BAND_PADDING * 2.0 + nodes_height;
    PreparedBand {
        section_id,
        depth,
        folder_path: context.and_then(|context| context.folder_path.clone()),
        default_name,
        terminal: context.is_some_and(|context| context.terminal),
        label_lines,
        description_lines,
        color: appearance.map(|appearance| appearance.color),
        nodes,
        header_height,
        height,
    }
}

fn place_branch_band(
    prepared: PreparedBand,
    left: f32,
    top: f32,
    geometries: &mut HashMap<String, NodeGeometry>,
    bands: &mut Vec<DepthBand>,
) {
    let band_rect = Rect::from_min_size(
        Pos2::new(left, top),
        Vec2::new(BRANCH_BAND_WIDTH, prepared.height),
    );
    let mut node_top = top + prepared.header_height + BAND_PADDING;
    let node_left = left + BAND_PADDING;
    let node_width = BRANCH_BAND_WIDTH - BAND_PADDING * 2.0;
    for node in prepared.nodes {
        let height = node.height;
        geometries.insert(
            node.id,
            NodeGeometry {
                rect: Rect::from_min_size(
                    Pos2::new(node_left, node_top),
                    Vec2::new(node_width, height),
                ),
                label_lines: node.label_lines,
                detail_lines: node.detail_lines,
            },
        );
        node_top += height + VERTICAL_GAP;
    }
    let collapsible_path = (prepared.depth > 1)
        .then(|| prepared.folder_path.clone())
        .flatten();
    bands.push(DepthBand {
        section_id: Some(prepared.section_id),
        depth: prepared.depth,
        folder_path: prepared.folder_path,
        collapsible_path,
        default_name: prepared.default_name,
        terminal: prepared.terminal,
        rect: band_rect,
        label_lines: prepared.label_lines,
        description_lines: prepared.description_lines,
        color: prepared.color,
    });
}

fn build_layered(
    viewport_width: f32,
    graph: &VisualGraph,
    custom_categories: &[CustomFileCategory],
    depth_appearances: &[DepthAppearance],
) -> CanvasLayout {
    let logical_width = viewport_width.max(MINIMUM_NODE_WIDTH + OUTER_PADDING * 2.0);
    let content_width = (logical_width - OUTER_PADDING * 2.0).max(MINIMUM_NODE_WIDTH);
    let node_area_width = (content_width - BAND_PADDING * 2.0).max(MINIMUM_NODE_WIDTH);
    let node_width = PREFERRED_NODE_WIDTH
        .min(node_area_width)
        .max(MINIMUM_NODE_WIDTH.min(node_area_width));
    let columns = fitting_columns(node_area_width, node_width);
    let mut levels = BTreeMap::<i32, Vec<&VisualNode>>::new();
    for node in &graph.nodes {
        levels.entry(node.y.round() as i32).or_default().push(node);
    }
    for nodes in levels.values_mut() {
        sort_nodes(nodes, custom_categories);
    }

    let mut geometries = HashMap::new();
    let mut bands = Vec::new();
    let mut band_top = OUTER_PADDING;
    for (display_level, (level_y, nodes)) in levels.iter().enumerate() {
        let context = graph
            .depth_contexts
            .iter()
            .find(|context| context.y == *level_y);
        let depth = context.map_or(display_level + 1, |context| context.depth);
        let appearance = depth_appearance(depth_appearances, context, depth);
        let default_name = context
            .map(|context| context.default_name.as_str())
            .filter(|name| !name.trim().is_empty())
            .unwrap_or("Depth");
        let name = appearance
            .map(|appearance| appearance.name.trim())
            .filter(|name| !name.is_empty())
            .unwrap_or(default_name);
        let header_characters = ((logical_width - 60.0) / 7.0).floor().max(12.0) as usize;
        let label_lines = wrap_text(&format!("Depth {depth} · {name}"), header_characters, 3);
        let description = appearance
            .map(|appearance| appearance.description.trim())
            .filter(|description| !description.is_empty())
            .or_else(|| context.map(|context| context.default_description.trim()))
            .unwrap_or_default();
        let description_lines = wrap_text(description, header_characters, 6);
        let header_height = header_height(&label_lines, &description_lines);
        let mut node_top = band_top + header_height + BAND_PADDING;
        for row in nodes.chunks(columns) {
            let prepared = row
                .iter()
                .map(|node| prepare_node(node, node_width))
                .collect::<Vec<_>>();
            let row_height = prepared
                .iter()
                .map(|node| node.height)
                .fold(MINIMUM_NODE_HEIGHT, f32::max);
            for (column, node) in prepared.into_iter().enumerate() {
                let left = OUTER_PADDING
                    + BAND_PADDING
                    + column as f32 * (node_width + HORIZONTAL_GAP);
                let top = node_top + (row_height - node.height) * 0.5;
                geometries.insert(
                    node.id,
                    NodeGeometry {
                        rect: Rect::from_min_size(
                            Pos2::new(left, top),
                            Vec2::new(node_width, node.height),
                        ),
                        label_lines: node.label_lines,
                        detail_lines: node.detail_lines,
                    },
                );
            }
            node_top += row_height + VERTICAL_GAP;
        }
        let band_bottom = node_top - VERTICAL_GAP + BAND_PADDING;
        bands.push(DepthBand {
            section_id: context.map(|context| context.id.clone()),
            depth,
            folder_path: context.and_then(|context| context.folder_path.clone()),
            collapsible_path: None,
            default_name: default_name.to_owned(),
            terminal: context.is_some_and(|context| context.terminal),
            rect: Rect::from_min_max(
                Pos2::new(OUTER_PADDING, band_top),
                Pos2::new(logical_width - OUTER_PADDING, band_bottom),
            ),
            label_lines,
            description_lines,
            color: appearance.map(|appearance| appearance.color),
        });
        band_top = band_bottom + BAND_GAP;
    }
    let bottom = bands
        .last()
        .map_or(OUTER_PADDING * 2.0, |band| band.rect.bottom() + OUTER_PADDING);
    CanvasLayout {
        nodes: geometries,
        bands,
        bounds: Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(logical_width, bottom)),
    }
}

fn header_height(label_lines: &[String], description_lines: &[String]) -> f32 {
    BAND_HEADER_PADDING
        + label_lines.len() as f32 * BAND_LABEL_LINE
        + description_lines.len() as f32 * BAND_DESCRIPTION_LINE
}

fn sort_nodes(nodes: &mut Vec<&VisualNode>, custom_categories: &[CustomFileCategory]) {
    nodes.sort_by(|left, right| {
        palette::sort_rank(left, custom_categories)
            .cmp(&palette::sort_rank(right, custom_categories))
            .then_with(|| left.x.total_cmp(&right.x))
            .then_with(|| {
                left.label
                    .to_ascii_lowercase()
                    .cmp(&right.label.to_ascii_lowercase())
            })
            .then_with(|| left.id.cmp(&right.id))
    });
}

fn depth_appearance<'a>(
    appearances: &'a [DepthAppearance],
    context: Option<&VisualDepthContext>,
    depth: usize,
) -> Option<&'a DepthAppearance> {
    context
        .and_then(|context| {
            appearances.iter().find(|appearance| {
                appearance.folder_path.is_some()
                    && appearance.folder_path == context.folder_path
            })
        })
        .or_else(|| {
            appearances.iter().find(|appearance| {
                appearance.folder_path.is_none() && appearance.depth == depth
            })
        })
}

fn fitting_columns(content_width: f32, node_width: f32) -> usize {
    (((content_width + HORIZONTAL_GAP) / (node_width + HORIZONTAL_GAP)).floor() as usize).max(1)
}

struct PreparedNode {
    id: String,
    height: f32,
    label_lines: Vec<String>,
    detail_lines: Vec<String>,
}

fn prepare_node(node: &VisualNode, width: f32) -> PreparedNode {
    let label_characters = ((width - LABEL_HORIZONTAL_RESERVE) / LABEL_CHARACTER_WIDTH)
        .floor()
        .max(8.0) as usize;
    let detail_characters = ((width - DETAIL_HORIZONTAL_RESERVE) / DETAIL_CHARACTER_WIDTH)
        .floor()
        .max(10.0) as usize;
    let label_lines = wrap_text(&node.label, label_characters, 16);
    let detail_lines = wrap_text(&node.detail, detail_characters, 10);
    let text_height = label_lines.len() as f32 * LABEL_LINE_HEIGHT
        + detail_lines.len() as f32 * DETAIL_LINE_HEIGHT;
    PreparedNode {
        id: node.id.clone(),
        height: (text_height + 54.0).max(MINIMUM_NODE_HEIGHT),
        label_lines,
        detail_lines,
    }
}

fn wrap_text(value: &str, maximum_characters: usize, maximum_lines: usize) -> Vec<String> {
    if value.is_empty() {
        return Vec::new();
    }
    let maximum = maximum_characters.max(1);
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in value.split_whitespace() {
        if word.chars().count() > maximum {
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            for chunk in word.chars().collect::<Vec<_>>().chunks(maximum) {
                lines.push(chunk.iter().collect());
            }
            continue;
        }
        let separator = usize::from(!current.is_empty());
        if current.chars().count() + separator + word.chars().count() > maximum {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.len() > maximum_lines {
        lines.truncate(maximum_lines);
        if let Some(last) = lines.last_mut() {
            if last.chars().count() >= maximum {
                let _ = last.pop();
            }
            last.push('…');
        }
    }
    lines
}

#[cfg(test)]
#[path = "support/layout_tests.rs"]
mod tests;
