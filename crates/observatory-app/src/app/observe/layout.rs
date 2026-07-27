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
    pub depth: usize,
    pub folder_path: Option<PathBuf>,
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
        let band_left = OUTER_PADDING;
        let band_right = logical_width - OUTER_PADDING;
        let header_text_width = (band_right - band_left - 24.0).max(80.0);
        let header_characters = (header_text_width / 7.0).floor().max(12.0) as usize;
        let default_name = context
            .map(|context| context.default_name.as_str())
            .filter(|name| !name.trim().is_empty())
            .unwrap_or("Depth");
        let name = appearance
            .map(|appearance| appearance.name.trim())
            .filter(|name| !name.is_empty())
            .unwrap_or(default_name);
        let label = format!("Depth {depth} · {name}");
        let label_lines = wrap_text(&label, header_characters, 3);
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
        let header_height = BAND_HEADER_PADDING
            + label_lines.len() as f32 * BAND_LABEL_LINE
            + description_lines.len() as f32 * BAND_DESCRIPTION_LINE;
        let mut row_top = band_top + header_height + BAND_PADDING;

        for row in nodes.chunks(columns) {
            let prepared = row
                .iter()
                .map(|node| prepare_node(node, node_width))
                .collect::<Vec<_>>();
            let row_height = prepared
                .iter()
                .map(|prepared| prepared.height)
                .fold(MINIMUM_NODE_HEIGHT, f32::max);

            for (column, prepared) in prepared.into_iter().enumerate() {
                let left = band_left
                    + BAND_PADDING
                    + column as f32 * (node_width + HORIZONTAL_GAP);
                let top = row_top + (row_height - prepared.height) * 0.5;
                geometries.insert(
                    prepared.id,
                    NodeGeometry {
                        rect: Rect::from_min_size(
                            Pos2::new(left, top),
                            Vec2::new(node_width, prepared.height),
                        ),
                        label_lines: prepared.label_lines,
                        detail_lines: prepared.detail_lines,
                    },
                );
            }
            row_top += row_height + VERTICAL_GAP;
        }

        let band_bottom = row_top - VERTICAL_GAP + BAND_PADDING;
        bands.push(DepthBand {
            depth,
            folder_path: context.and_then(|context| context.folder_path.clone()),
            default_name: default_name.to_owned(),
            terminal: context.is_some_and(|context| context.terminal),
            rect: Rect::from_min_max(
                Pos2::new(band_left, band_top),
                Pos2::new(band_right, band_bottom),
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
    let height = (text_height + 54.0).max(MINIMUM_NODE_HEIGHT);
    PreparedNode {
        id: node.id.clone(),
        height,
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
            let characters = word.chars().collect::<Vec<_>>();
            for chunk in characters.chunks(maximum) {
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
mod tests {
    use std::path::PathBuf;

    use observatory_domain::Confidence;
    use super::{build, fitting_columns, wrap_text};
    use crate::app::observe::model::{VisualGraph, VisualNode, VisualNodeKind};

    #[test]
    fn responsive_levels_wrap_to_the_available_width() {
        assert_eq!(fitting_columns(220.0, 220.0), 1);
        assert_eq!(fitting_columns(470.0, 220.0), 2);
        assert_eq!(fitting_columns(720.0, 220.0), 3);
    }

    #[test]
    fn long_unbroken_names_wrap_instead_of_escaping_nodes() {
        let lines = wrap_text("an-extremely-long-file-name-without-spaces.rs", 12, 8);
        assert!(lines.len() > 1);
        assert!(lines.iter().all(|line| line.chars().count() <= 12));
    }

    #[test]
    fn folders_and_readmes_are_grouped_first_at_every_depth() {
        let node = |id: &str, label: &str, kind, path: &str| VisualNode {
            id: id.to_owned(),
            label: label.to_owned(),
            detail: String::new(),
            x: 0.0,
            y: 1.0,
            kind,
            confidence: Confidence::Exact,
            path: Some(PathBuf::from(path)),
            file_id: None,
            symbol_id: None,
        };
        let graph = VisualGraph {
            nodes: vec![
                node("rust", "main.rs", VisualNodeKind::File, "main.rs"),
                node("readme", "README.md", VisualNodeKind::File, "README.md"),
                node("folder", "src", VisualNodeKind::Directory, "src"),
            ],
            edges: Vec::new(),
            depth_contexts: Vec::new(),
        };
        let layout = build(900.0, &graph, &[], &[]);
        let folder = layout.nodes["folder"].rect.left();
        let readme = layout.nodes["readme"].rect.left();
        let rust = layout.nodes["rust"].rect.left();
        assert!(folder < readme && readme < rust);
    }
}
