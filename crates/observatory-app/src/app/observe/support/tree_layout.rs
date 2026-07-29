use std::{
    collections::{BTreeMap, HashMap},
    path::PathBuf,
};

use eframe::egui::{Pos2, Rect, Vec2};
use observatory_project_state::{CustomFileCategory, DepthAppearance, RgbColor};

use super::{
    layout::{
        BAND_PADDING, BRANCH_BAND_WIDTH, CanvasLayout, DepthBand, NodeGeometry,
        OUTER_PADDING, PreparedNode, VERTICAL_GAP, depth_appearance, header_height,
        prepare_node, sort_nodes, wrap_text,
    },
    model::{VisualDepthContext, VisualGraph, VisualNode},
};

const TREE_COLUMN_GAP: f32 = 82.0;
const TREE_BRANCH_GAP: f32 = 24.0;

pub(crate) fn build(
    viewport_width: f32,
    graph: &VisualGraph,
    custom_categories: &[CustomFileCategory],
    depth_appearances: &[DepthAppearance],
    branch_offsets: &HashMap<String, Vec2>,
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

    let mut columns = BTreeMap::<usize, Vec<PreparedBand>>::new();
    for (section_id, mut nodes) in grouped {
        sort_nodes(&mut nodes, custom_categories);
        let context = contexts.get(section_id.as_str()).copied();
        let depth = context.map_or(1, |context| context.depth);
        columns.entry(depth).or_default().push(prepare_band(
            section_id,
            context,
            depth,
            nodes,
            depth_appearances,
        ));
    }

    let mut geometries = HashMap::new();
    let mut bands = Vec::new();
    for (depth, mut prepared_bands) in columns {
        let left = OUTER_PADDING
            + depth.saturating_sub(1) as f32 * (BRANCH_BAND_WIDTH + TREE_COLUMN_GAP);
        for prepared in &mut prepared_bands {
            prepared.desired_top = prepared
                .anchor_node_id
                .as_deref()
                .and_then(|node_id| geometries.get(node_id))
                .map_or(OUTER_PADDING, |geometry: &NodeGeometry| {
                    (geometry.rect.center().y - prepared.header_height * 0.5)
                        .max(OUTER_PADDING)
                });
        }
        prepared_bands.sort_by(|left, right| {
            left.desired_top
                .total_cmp(&right.desired_top)
                .then_with(|| left.folder_path.cmp(&right.folder_path))
                .then_with(|| left.section_id.cmp(&right.section_id))
        });
        let tops = resolve_vertical_positions(&prepared_bands);
        for (prepared, top) in prepared_bands.into_iter().zip(tops) {
            let offset = branch_offsets
                .get(&prepared.section_id)
                .copied()
                .unwrap_or(Vec2::ZERO);
            place_band(
                prepared,
                left + offset.x,
                top + offset.y,
                &mut geometries,
                &mut bands,
            );
        }
    }

    let bounds = content_bounds(viewport_width, &geometries, &bands);
    CanvasLayout {
        nodes: geometries,
        bands,
        bounds,
    }
}

struct PreparedBand {
    section_id: String,
    depth: usize,
    folder_path: Option<PathBuf>,
    anchor_node_id: Option<String>,
    default_name: String,
    terminal: bool,
    label_lines: Vec<String>,
    description_lines: Vec<String>,
    color: Option<RgbColor>,
    nodes: Vec<PreparedNode>,
    header_height: f32,
    height: f32,
    desired_top: f32,
}

fn prepare_band(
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
        anchor_node_id: context.and_then(|context| context.anchor_node_id.clone()),
        default_name,
        terminal: context.is_some_and(|context| context.terminal),
        label_lines,
        description_lines,
        color: appearance.map(|appearance| appearance.color),
        nodes,
        header_height,
        height,
        desired_top: OUTER_PADDING,
    }
}

fn resolve_vertical_positions(bands: &[PreparedBand]) -> Vec<f32> {
    let mut positions = Vec::with_capacity(bands.len());
    let mut previous_bottom = f32::NEG_INFINITY;
    for band in bands {
        let top = band
            .desired_top
            .max(previous_bottom + TREE_BRANCH_GAP)
            .max(OUTER_PADDING);
        positions.push(top);
        previous_bottom = top + band.height;
    }
    positions
}

fn place_band(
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
        header_height: prepared.header_height,
        label_lines: prepared.label_lines,
        description_lines: prepared.description_lines,
        color: prepared.color,
    });
}

fn content_bounds(
    viewport_width: f32,
    geometries: &HashMap<String, NodeGeometry>,
    bands: &[DepthBand],
) -> Rect {
    let mut minimum = Pos2::new(0.0, 0.0);
    let mut maximum = Pos2::new(viewport_width.max(BRANCH_BAND_WIDTH), OUTER_PADDING * 2.0);
    for rect in bands
        .iter()
        .map(|band| band.rect)
        .chain(geometries.values().map(|geometry| geometry.rect))
    {
        minimum.x = minimum.x.min(rect.left() - OUTER_PADDING);
        minimum.y = minimum.y.min(rect.top() - OUTER_PADDING);
        maximum.x = maximum.x.max(rect.right() + OUTER_PADDING);
        maximum.y = maximum.y.max(rect.bottom() + OUTER_PADDING);
    }
    Rect::from_min_max(minimum, maximum)
}

#[cfg(test)]
mod tests {
    use super::{PreparedBand, resolve_vertical_positions};

    fn band(desired_top: f32, height: f32) -> PreparedBand {
        PreparedBand {
            section_id: String::new(),
            depth: 1,
            folder_path: None,
            anchor_node_id: None,
            default_name: String::new(),
            terminal: false,
            label_lines: Vec::new(),
            description_lines: Vec::new(),
            color: None,
            nodes: Vec::new(),
            header_height: 0.0,
            height,
            desired_top,
        }
    }

    #[test]
    fn sibling_branches_stack_vertically_without_overlap() {
        let bands = vec![band(30.0, 100.0), band(40.0, 80.0)];
        let positions = resolve_vertical_positions(&bands);
        assert!(positions[1] >= positions[0] + 124.0);
    }
}
