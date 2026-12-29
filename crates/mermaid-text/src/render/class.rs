//! Renderer for [`ClassDiagram`] (UML class diagrams).
//!
//! # Layout strategy
//!
//! 1. Synthesise an internal [`Graph`] with one [`Node`] per class. The node's
//!    `label` is crafted so that [`Node::label_width`] and
//!    [`Node::label_line_count`] return the desired box dimensions — the
//!    layered layout allocates correctly-sized grid cells.
//! 2. Call [`layout::layered::layout`] (top-to-bottom direction) to compute
//!    `(col, row)` positions.
//! 3. Allocate a `Vec<Vec<char>>` canvas and paint class boxes via
//!    `paint_class_box`.
//! 4. Route relations on a separate obstacle grid using the shared A* router.
//! 5. Paint class-diagram–specific endpoint glyphs (triangles, diamonds, arrows).
//!
//! # Default direction
//!
//! The default direction is **TB** (top-to-bottom), matching the most common
//! reading order for UML class hierarchies. This deviates from Mermaid's web
//! renderer default of BT (bottom-to-top) — the TB choice aligns better with
//! the terminal reading convention where parents appear above children.
//!
//! # Endpoint glyphs (class-diagram specific)
//!
//! These are **not** added to [`crate::types::EdgeEndpoint`] because they are
//! class-diagram–specific and would pollute the shared flowchart type. Instead
//! they are painted directly from polyline direction analysis.
//!
//! | Relationship            | Unicode glyph | ASCII fallback |
//! |-------------------------|---------------|----------------|
//! | Inheritance / Realization | `△`         | `^`            |
//! | Composition             | `◆`           | `#`            |
//! | Aggregation             | `◇`           | `*`            |
//! | Directed association    | `▸`/`▾`/`◂`/`▴` (existing arrow glyphs) | |
//! | Plain                   | no tip glyph  |                |

use crate::layout::grid::{EdgeLineStyle, Grid};
use std::collections::{HashMap, HashSet};
use unicode_width::UnicodeWidthStr;

use crate::class::{Class, ClassDiagram, Member, RelKind, Relation};
use crate::layout::layered::{LayoutConfig, LayoutResult, layout as layered_layout};
use crate::render::box_table::{
    NAME_PAD, grid_to_string_with_marks, put_cell as put, put_str_with_marks,
};
use crate::types::{Direction, Edge, EdgeEndpoint, EdgeStyle, Graph, Node, NodeShape};

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

/// Interior horizontal padding on each side of box content.
const INTERIOR_PAD: usize = NAME_PAD;

/// Minimum gap (terminal cells) between adjacent class boxes (added on top of
/// the layered layout's own gap so boxes never visually merge).
const BOX_GAP: usize = 2;

// ---------------------------------------------------------------------------
// Public entry point
// ---------------------------------------------------------------------------

/// Render a `classDiagram` as a Unicode box-drawing string.
///
/// The optional `max_width` is accepted for API parity with other renderers
/// but v1 does not apply width-driven compaction — the diagram renders at its
/// natural size.
///
/// # Returns
///
/// A multi-line `String` containing the diagram rendered with Unicode
/// box-drawing characters. Returns an empty string when `chart.classes` is
/// empty.
pub fn render(chart: &ClassDiagram, _max_width: Option<usize>) -> String {
    if chart.classes.is_empty() {
        return String::new();
    }

    // 1. Compute per-class box geometry.
    // Leave enough border cells for distinct relation endpoints, even on short names.
    let mut degree = HashMap::new();
    for rel in &chart.relations {
        *degree.entry(&rel.from).or_insert(0) += 1;
        *degree.entry(&rel.to).or_insert(0) += 1;
    }
    let boxes: Vec<_> = chart
        .classes
        .iter()
        .map(|class| {
            let mut geo = compute_box_geometry(class);
            geo.box_width = geo
                .box_width
                .max(2 + degree.get(&class.name).copied().unwrap_or(0));
            geo
        })
        .collect();

    // 2. Synthesise the internal Graph so we can reuse the layered layout.
    let graph = synthesise_graph(chart, &boxes);

    // 3. Run layout (TB direction).
    let config = LayoutConfig {
        // Give busy fan-outs separate turn rows without unbounded vertical growth.
        layer_gap: degree.values().copied().max().unwrap_or(0).clamp(4, 10),
        node_gap: 2,
        ..LayoutConfig::default()
    };
    let LayoutResult { positions } = layered_layout(&graph, &config);

    if positions.is_empty() {
        return String::new();
    }

    let bounds: HashMap<_, _> = boxes
        .iter()
        .filter_map(|b| {
            let &(x, y) = positions.get(&b.class_name)?;
            Some((
                b.class_name.as_str(),
                Bounds {
                    left: x,
                    top: y,
                    right: x + b.box_width - 1,
                    bottom: y + b.box_height - 1,
                },
            ))
        })
        .collect();
    let routes = plan_routes(chart, &bounds);
    let margin = if routes.iter().any(|r| r.side) {
        BOX_GAP + 1
    } else {
        0
    };
    let width = bounds.values().map(|b| b.right + 1).max().unwrap_or(1) + margin + BOX_GAP;
    let height = bounds.values().map(|b| b.bottom + 1).max().unwrap_or(1) + BOX_GAP;
    let mut grid = vec![vec![' '; width]; height];
    let mut combining_marks = HashMap::new();
    for (class, geo) in chart.classes.iter().zip(&boxes) {
        if let Some(&(x, y)) = positions.get(&class.name) {
            paint_class_box(&mut grid, &mut combining_marks, y, x + margin, class, geo);
        }
    }
    if routes.is_empty() {
        return grid_to_string_with_marks(&grid, &combining_marks);
    }
    let mut lanes = Grid::new(width, height);
    for b in bounds.values() {
        lanes.mark_node_box(
            b.left + margin,
            b.top,
            b.right - b.left + 1,
            b.bottom - b.top + 1,
        );
    }
    let mut labels = vec![];
    for route in routes {
        if let Some(path) = route.draw(&mut lanes, &mut grid, margin)
            && let Some(label) = route.rel.label.as_deref().filter(|s| !s.is_empty())
        {
            labels.push((path, label));
        }
    }
    // Wait until every edge is known before looking for free label cells.
    for (path, label) in labels {
        // Match the cell writer, which advances per scalar (including combining marks).
        let width = label
            .chars()
            .filter_map(unicode_width::UnicodeWidthChar::width)
            .sum();
        let (x, y) = label_position(&grid, &lanes, &path, width);
        let end = x + width;
        if grid[y].len() < end {
            grid[y].resize(end, ' ');
        }
        put_str_with_marks(&mut grid, &mut combining_marks, y, x, label);
    }
    grid_to_string_with_marks(&grid, &combining_marks)
}

// ---------------------------------------------------------------------------
// Box geometry
// ---------------------------------------------------------------------------

/// Precomputed dimensions for a class box.
pub(crate) struct BoxGeometry {
    /// The class name (key for position lookup).
    pub class_name: String,
    /// Total box width in terminal cells (including borders).
    pub box_width: usize,
    /// Total box height in rows (including borders).
    pub box_height: usize,
}

/// Compute the box geometry for a single class.
fn compute_box_geometry(class: &Class) -> BoxGeometry {
    let has_stereotype = class.stereotype.is_some();

    // Header content width: name or stereotype label, whichever is wider.
    let name_w = class.name.width();
    let stereo_w = class
        .stereotype
        .as_ref()
        .map(|s| format!("<<{}>>", s.label()).width())
        .unwrap_or(0);
    let header_content_w = name_w.max(stereo_w);
    // box_width = border (1) + pad + content + pad + border (1).
    let header_box_w = header_content_w + 2 * INTERIOR_PAD + 2;

    // Member rows width: visibility (1) + space + content.
    let member_content_w = class
        .members
        .iter()
        .map(member_display_width)
        .max()
        .unwrap_or(0);
    let member_box_w = if member_content_w > 0 {
        member_content_w + 2 * INTERIOR_PAD + 2
    } else {
        0
    };

    let box_width = header_box_w.max(member_box_w).max(6);

    // Height: top_border(1) + stereotype?(1) + name(1) + divider?(1) + members + bottom(1)
    let body_rows = if !class.members.is_empty() {
        1 + class.members.len() // divider + member rows
    } else {
        0
    };
    let box_height = 1 // top border
        + if has_stereotype { 1 } else { 0 }
        + 1 // name row
        + body_rows
        + 1; // bottom border

    BoxGeometry {
        class_name: class.name.clone(),
        box_width,
        box_height,
    }
}

/// Display width of a formatted member line (without the leading INTERIOR_PAD).
fn member_display_width(m: &Member) -> usize {
    format_member(m).width()
}

// ---------------------------------------------------------------------------
// Graph synthesis
// ---------------------------------------------------------------------------

/// Build an internal [`Graph`] from the class diagram to reuse the layered
/// layout. Each class becomes a [`Node`] with a crafted label whose width and
/// line count match the box dimensions (minus borders).
fn synthesise_graph(chart: &ClassDiagram, boxes: &[BoxGeometry]) -> Graph {
    let mut graph = Graph::new(Direction::TopToBottom);

    for (class, geo) in chart.classes.iter().zip(boxes.iter()) {
        // Interior dimensions (excluding borders).
        let interior_w = geo.box_width.saturating_sub(2);
        let interior_h = geo.box_height.saturating_sub(2);
        // Craft a label that drives label_width() = interior_w and
        // label_line_count() = interior_h. The label text is never rendered —
        // paint_class_box draws the actual box.
        let filler_line = " ".repeat(interior_w.max(1));
        let label = std::iter::repeat_n(filler_line.as_str(), interior_h.max(1))
            .collect::<Vec<_>>()
            .join("\n");

        graph
            .nodes
            .push(Node::new(&class.name, label, NodeShape::Rectangle));
    }

    for rel in &chart.relations {
        graph.edges.push(Edge {
            from: rel.from.clone(),
            to: rel.to.clone(),
            label: None,
            style: if rel.kind.is_dashed() {
                EdgeStyle::Dotted
            } else {
                EdgeStyle::Solid
            },
            end: EdgeEndpoint::None,
            start: EdgeEndpoint::None,
        });
    }

    graph
}

// ---------------------------------------------------------------------------
// Box painting
// ---------------------------------------------------------------------------

/// Paint a class box onto the character grid at position `(col, row)`.
fn paint_class_box(
    grid: &mut [Vec<char>],
    marks: &mut std::collections::HashMap<(usize, usize), String>,
    row: usize,
    col: usize,
    class: &Class,
    geo: &BoxGeometry,
) {
    let left = col;
    let right = col + geo.box_width - 1;
    let interior_w = geo.box_width - 2;

    // Top border.
    put(grid, row, left, '┌');
    for c in (left + 1)..right {
        put(grid, row, c, '─');
    }
    put(grid, row, right, '┐');

    let mut cur_row = row + 1;

    // Optional stereotype row: `<<name>>` centred.
    if let Some(stereo) = &class.stereotype {
        let label = format!("<<{}>>", stereo.label());
        let lw = label.width();
        let offset = (interior_w.saturating_sub(lw)) / 2;
        put(grid, cur_row, left, '│');
        put_str_with_marks(grid, marks, cur_row, left + 1 + offset, &label);
        put(grid, cur_row, right, '│');
        cur_row += 1;
    }

    // Name row — centred.
    {
        let name_w = class.name.width();
        let offset = (interior_w.saturating_sub(name_w)) / 2;
        put(grid, cur_row, left, '│');
        put_str_with_marks(grid, marks, cur_row, left + 1 + offset, &class.name);
        put(grid, cur_row, right, '│');
        cur_row += 1;
    }

    if class.members.is_empty() {
        // No body — close with bottom border.
        put(grid, cur_row, left, '└');
        for c in (left + 1)..right {
            put(grid, cur_row, c, '─');
        }
        put(grid, cur_row, right, '┘');
        return;
    }

    // Divider between header and body.
    put(grid, cur_row, left, '├');
    for c in (left + 1)..right {
        put(grid, cur_row, c, '─');
    }
    put(grid, cur_row, right, '┤');
    cur_row += 1;

    // Member rows — left-aligned with INTERIOR_PAD indent.
    for member in &class.members {
        let text = format_member(member);
        put(grid, cur_row, left, '│');
        put_str_with_marks(grid, marks, cur_row, left + 1 + INTERIOR_PAD, &text);
        put(grid, cur_row, right, '│');
        cur_row += 1;
    }

    // Bottom border.
    put(grid, cur_row, left, '└');
    for c in (left + 1)..right {
        put(grid, cur_row, c, '─');
    }
    put(grid, cur_row, right, '┘');
}

/// Format a member for display inside a class box.
fn format_member(m: &Member) -> String {
    match m {
        Member::Attribute(a) => {
            let vis = a
                .visibility
                .map(|v| v.as_char().to_string())
                .unwrap_or_else(|| " ".to_string());
            let suffix = if a.is_static { "$" } else { "" };
            if a.type_name.is_empty() {
                format!("{vis}{}{suffix}", a.name)
            } else {
                format!("{vis}{} {}{suffix}", a.name, a.type_name)
            }
        }
        Member::Method(mt) => {
            let vis = mt
                .visibility
                .map(|v| v.as_char().to_string())
                .unwrap_or_else(|| " ".to_string());
            let ret = mt
                .return_type
                .as_ref()
                .map(|r| format!(" {r}"))
                .unwrap_or_default();
            let static_s = if mt.is_static { "$" } else { "" };
            let abs_s = if mt.is_abstract { "*" } else { "" };
            format!("{vis}{}({}){ret}{static_s}{abs_s}", mt.name, mt.params)
        }
    }
}

// ---------------------------------------------------------------------------
// Relation painting
// ---------------------------------------------------------------------------

type Cell = (usize, usize);

#[derive(Clone, Copy)]
struct Bounds {
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
}

struct Route<'a> {
    rel: &'a Relation,
    start: Cell,
    end: Cell,
    side: bool,
    turn: Option<usize>,
}

fn plan_routes<'a>(chart: &'a ClassDiagram, boxes: &HashMap<&str, Bounds>) -> Vec<Route<'a>> {
    let mut side_ports = HashSet::new();
    let mut ports: HashMap<Cell, Vec<(usize, usize, bool)>> = HashMap::new();
    let mut routes = vec![];
    for rel in &chart.relations {
        let (Some(&a), Some(&b)) = (boxes.get(rel.from.as_str()), boxes.get(rel.to.as_str()))
        else {
            continue;
        };
        // Give a long edge on the left boundary a separate approach, rather than
        // sharing both ports with the chain it bypasses.
        let side = a.left == 0
            && b.left == 0
            && a.top != b.top
            && boxes
                .values()
                .any(|c| c.top > a.top.min(b.top) && c.top < a.top.max(b.top))
            && !side_ports.contains(&(0, a.top + 1))
            && !side_ports.contains(&(0, b.top + 1));
        let (start, end) = if side {
            side_ports.insert((0, a.top + 1));
            side_ports.insert((0, b.top + 1));
            ((0, a.top + 1), (0, b.top + 1))
        } else {
            let src = (a.left, if b.bottom < a.top { a.top } else { a.bottom });
            let dst = (b.left, if a.bottom < b.top { b.top } else { b.bottom });
            ports
                .entry(src)
                .or_default()
                .push((b.left, routes.len(), true));
            ports
                .entry(dst)
                .or_default()
                .push((a.left, routes.len(), false));
            (src, dst)
        };
        routes.push(Route {
            rel,
            start,
            end,
            side,
            turn: None,
        });
    }
    // Assign ports left to right in peer order to avoid crossing siblings.
    for b in boxes.values() {
        for y in [b.top, b.bottom] {
            let Some(face) = ports.get_mut(&(b.left, y)) else {
                continue;
            };
            face.sort_by_key(|p| p.0);
            let width = b.right - b.left + 1;
            let count = face.len();
            let first = b.left + (width - count).div_ceil(2);
            for (offset, &(peer_left, i, source)) in face.iter().enumerate() {
                // Stagger fan-out turns in the gap. Outermost lines turn first.
                let route = &mut routes[i];
                if source && count > 1 && route.end.1 > y + count {
                    let rank = if peer_left >= b.left {
                        count - offset
                    } else {
                        offset + 1
                    };
                    route.turn = Some(y + rank);
                }
                let port = if source {
                    &mut route.start
                } else {
                    &mut route.end
                };
                port.0 = first + offset;
            }
        }
    }
    routes.sort_by_key(|r| r.start.0.abs_diff(r.end.0) + r.start.1.abs_diff(r.end.1));
    routes
}

impl Route<'_> {
    fn draw(&self, lanes: &mut Grid, grid: &mut [Vec<char>], margin: usize) -> Option<Vec<Cell>> {
        let (x, y) = (self.start.0 + margin, self.start.1);
        let (u, v) = (self.end.0 + margin, self.end.1);
        let from = match self.rel.kind {
            RelKind::Composition => '◆',
            RelKind::Aggregation => '◇',
            RelKind::Realization | RelKind::Inheritance => '△',
            _ if self.side => '┤',
            _ if y > v => '┴',
            _ => '┬',
        };
        let directed = matches!(
            self.rel.kind,
            RelKind::AssociationDirected | RelKind::Dependency
        );
        let to = match (self.side, y < v, directed) {
            (true, _, true) => '▸',
            (true, _, false) => '┤',
            (_, true, true) => '▾',
            (_, true, false) => '┴',
            (_, false, true) => '▴',
            (_, false, false) => '┬',
        };
        // Try two bends in the inter-layer gap or outside margin first. Only
        // search the full canvas if this would cross a box or an existing edge.
        let middle = self
            .turn
            .unwrap_or(if y == v { y + 1 } else { (y + v) / 2 });
        let bends = if self.side {
            [(0, y), (0, v)]
        } else {
            [(x, middle), (u, middle)]
        };
        let candidate = polyline((x, y), bends, (u, v));
        let path = if candidate[1..candidate.len() - 1]
            .iter()
            .all(|&(c, r)| lanes.edge_occupied_cost(c, r) == 0)
        {
            lanes.draw_path(candidate, to)?
        } else {
            lanes.route_edge(x, y, u, v, self.side, to)?
        };
        if self.rel.kind.is_dashed() {
            lanes.overdraw_path_style(&path, EdgeLineStyle::Dotted);
        }
        for &(col, row) in &path {
            if !lanes.is_node_box(col, row) {
                put(grid, row, col, lanes.get(col, row));
            }
        }
        put(grid, y, x, from);
        put(grid, v, u, to);
        Some(path)
    }
}

// Expand axis-aligned segments into the adjacent cells expected by Grid.
fn polyline(start: Cell, bends: [Cell; 2], end: Cell) -> Vec<Cell> {
    let mut path = vec![start];
    let (mut x, mut y) = start;
    for (u, v) in [bends[0], bends[1], end] {
        while (x, y) != (u, v) {
            x = x.saturating_add_signed((u as isize - x as isize).signum());
            y = y.saturating_add_signed((v as isize - y as isize).signum());
            path.push((x, y));
        }
    }
    path
}

fn label_position(grid: &[Vec<char>], lanes: &Grid, path: &[Cell], w: usize) -> Cell {
    let free = |x: usize, y: usize| {
        x + w <= grid[y].len() && (x..x + w).all(|c| !lanes.is_node_box(c, y) && grid[y][c] == ' ')
    };
    let mut best = None;
    for (i, &(x, y)) in path.iter().enumerate() {
        if i == 0 || i + 1 == path.len() {
            continue;
        }
        let vertical = path[i - 1].0 == x && path[i + 1].0 == x;
        for (rank, col) in [Some(x + 1), x.checked_sub(w)]
            .into_iter()
            .flatten()
            .enumerate()
        {
            if free(col, y) {
                let item = (!vertical, (2 * i).abs_diff(path.len() - 1), rank, y, col);
                if best.is_none_or(|prev| item < prev) {
                    best = Some(item);
                }
            }
        }
    }
    if let Some((_, _, _, y, x)) = best {
        return (x, y);
    }
    // Keep an oversized label intact rather than overwriting a class or
    // clipping a wide glyph. Only the affected output line needs extending.
    let (_, y) = path[path.len() / 2];
    (grid[y].len() + 1, y)
}
// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::class::parse;

    #[test]
    fn render_empty_diagram_returns_empty_string() {
        let diag = ClassDiagram::default();
        assert_eq!(render(&diag, None), "");
    }

    #[test]
    fn render_single_bare_class_contains_name() {
        let diag = parse("classDiagram\nclass Animal").unwrap();
        let out = render(&diag, None);
        assert!(out.contains("Animal"), "missing name in:\n{out}");
        assert!(out.contains('┌'), "missing top border in:\n{out}");
        assert!(out.contains('└'), "missing bottom border in:\n{out}");
    }

    #[test]
    fn render_class_with_members_contains_members() {
        let src = "classDiagram\nclass Animal {\n    +String name\n    +speak() void\n}";
        let diag = parse(src).unwrap();
        let out = render(&diag, None);
        assert!(out.contains("Animal"), "missing class name in:\n{out}");
        assert!(out.contains("name"), "missing attribute in:\n{out}");
        assert!(out.contains("speak"), "missing method in:\n{out}");
    }

    #[test]
    fn render_stereotype_appears_in_box() {
        let src = "classDiagram\nclass IShape {\n    <<interface>>\n    +draw()\n}";
        let diag = parse(src).unwrap();
        let out = render(&diag, None);
        assert!(
            out.contains("<<interface>>"),
            "missing stereotype in:\n{out}"
        );
    }

    #[test]
    fn render_two_classes_with_relation_produces_both_names() {
        let src = "classDiagram\nAnimal <|-- Dog";
        let diag = parse(src).unwrap();
        let out = render(&diag, None);
        assert!(out.contains("Animal"), "missing Animal in:\n{out}");
        assert!(out.contains("Dog"), "missing Dog in:\n{out}");
    }

    #[test]
    fn render_no_panic_on_all_relation_kinds() {
        let kinds = [
            "A <|-- B", "A --|> B", "A *-- B", "A o-- B", "A --> B", "A -- B", "A <|.. B",
            "A ..|> B", "A ..> B", "A <.. B",
        ];
        for src in kinds {
            let full = format!("classDiagram\n{src}");
            let diag = parse(&full).unwrap();
            let out = render(&diag, None);
            assert!(!out.is_empty(), "empty render for {src:?}");
        }
    }

    #[test]
    fn format_member_attribute_with_type() {
        let m = Member::Attribute(crate::class::Attribute {
            visibility: Some(crate::class::Visibility::Public),
            name: "count".to_string(),
            type_name: "int".to_string(),
            is_static: false,
        });
        assert_eq!(format_member(&m), "+count int");
    }

    #[test]
    fn format_member_method_with_params_and_return() {
        let m = Member::Method(crate::class::Method {
            visibility: Some(crate::class::Visibility::Public),
            name: "add".to_string(),
            params: "x: int".to_string(),
            return_type: Some("int".to_string()),
            is_static: false,
            is_abstract: false,
        });
        assert_eq!(format_member(&m), "+add(x: int) int");
    }

    #[test]
    fn format_member_static_adds_dollar() {
        let m = Member::Attribute(crate::class::Attribute {
            visibility: Some(crate::class::Visibility::Public),
            name: "INSTANCE".to_string(),
            type_name: "Singleton".to_string(),
            is_static: true,
        });
        let s = format_member(&m);
        assert!(s.ends_with('$'), "expected '$' suffix in {s:?}");
    }

    #[test]
    fn render_class_with_relation_and_label() {
        let src = "classDiagram\nAnimal <|-- Dog : inherits";
        let diag = parse(src).unwrap();
        let out = render(&diag, None);
        assert!(out.contains("inherits"), "missing label in:\n{out}");
    }

    #[test]
    fn render_output_has_no_trailing_whitespace_on_any_line() {
        let src = "classDiagram\nclass Animal {\n    +String name\n}\nclass Dog\nAnimal <|-- Dog";
        let diag = parse(src).unwrap();
        let out = render(&diag, None);
        for (i, line) in out.lines().enumerate() {
            assert_eq!(
                line,
                line.trim_end(),
                "trailing whitespace on line {i}: {line:?}"
            );
        }
    }
}
