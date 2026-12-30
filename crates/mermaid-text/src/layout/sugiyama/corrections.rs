//! Corrections to the positions `ascii-dag` returns, so that upgrading the
//! library past 0.9 does not move diagrams around. See
//! `docs/issues/layout-determinism.md`.
//!
//! Two parts: [`level_offsets`] places levels along the flow as 0.9 did, and
//! [`align`] straightens what 0.10 compacts across the flow. No pass in
//! [`align`] may put a node on a subgraph it is not in ([`Blocks`]).

use std::collections::{HashMap, HashSet};

use crate::layout::layered::{node_box_height, node_box_width};
use crate::layout::subgraph::compute_subgraph_bounds;
use crate::types::{Edge, Graph, Subgraph};

/// Rows a subgraph border takes before its first and after its last level
/// (`SUBGRAPH_V_PAD_TOP` and `SUBGRAPH_V_PAD_BOTTOM` in `ascii-dag` 0.9).
const BORDER_BEFORE: usize = 3;
const BORDER_AFTER: usize = 2;
/// Most routing rows one level reserves (`MAX_SLOTS_PER_LEVEL` in 0.9).
const MAX_SLOTS: usize = 8;
/// Rows 0.9 left between two levels: more in a diagram with any edge label,
/// to fit the label row, and the same for every level of that diagram.
const LEVEL_GAP: usize = 2;
const LEVEL_GAP_WITH_LABELS: usize = 4;

/// A node's level and its extent across the flow, as the library placed it.
pub(super) struct Placed {
    pub level: usize,
    pub cross: usize,
    pub cross_size: usize,
    pub flow_size: usize,
}

/// Flow-axis start of every level, computed the way `ascii-dag` 0.9 did and
/// the post-passes are tuned to. Since 0.10 the library budgets label rows
/// and routing rows per level, which shifts nearly every diagram.
///
/// A port of 0.9.1's `compute_level_y_extras` and the slot assignment in
/// `algorithms/sugiyama/heap.rs`, with one difference: routing rows are
/// counted from the cross-axis positions 0.11 returns, not 0.9's.
///
/// `edges` are the ones the library was given; `dummies` counts its
/// long-edge stand-ins in each level.
pub(super) fn level_offsets(
    graph: &Graph,
    nodes: &HashMap<&str, Placed>,
    edges: &[&Edge],
    dummies: &[usize],
) -> Vec<usize> {
    let slots = routing_slots(nodes, edges, dummies.len());
    let between_levels = if edges.iter().any(|e| e.label.is_some()) {
        LEVEL_GAP_WITH_LABELS
    } else {
        LEVEL_GAP
    };
    let levels = dummies.len();
    // A single level gets no border rows: the library reserved none.
    let border = |level: usize, last: bool| {
        if levels < 2 {
            return 0;
        }
        deepest_stack(graph, nodes, level, last)
    };
    let mut start = BORDER_BEFORE * border(0, false);
    let mut offsets = Vec::with_capacity(levels);
    for level in 0..levels {
        offsets.push(start);
        let on_level = nodes.values().filter(|n| n.level == level);
        let routing = slots[level].max(dummies[level]).saturating_sub(1);
        start += on_level.map(|n| n.flow_size).max().unwrap_or(1)
            + between_levels
            + routing
            + BORDER_AFTER * border(level, true)
            + BORDER_BEFORE * border(level + 1, false);
    }
    offsets
}

/// Routing rows each level needs. A source gets one row for all its edges
/// to later levels, shared with other sources whose edges run clear of it.
/// Edges straight down to the next level need none.
fn routing_slots(nodes: &HashMap<&str, Placed>, edges: &[&Edge], levels: usize) -> Vec<usize> {
    let mut rows: Vec<Vec<Vec<(usize, usize)>>> = vec![Vec::new(); levels];
    let mut row_of: HashMap<&str, usize> = HashMap::new();
    for edge in edges {
        let (Some(a), Some(b)) = (nodes.get(edge.from.as_str()), nodes.get(edge.to.as_str()))
        else {
            continue;
        };
        let (x, y) = (a.cross + a.cross_size / 2, b.cross + b.cross_size / 2);
        let straight = x == y && b.level == a.level + 1;
        if b.level <= a.level || straight {
            continue;
        }
        let span = (x.min(y), x.max(y));
        let level = &mut rows[a.level];
        match row_of.get(edge.from.as_str()) {
            Some(&row) => widen(&mut level[row], span),
            None => {
                row_of.insert(edge.from.as_str(), claim_row(level, span));
            }
        }
    }
    rows.iter().map(Vec::len).collect()
}

/// Add `span` to the row its source already holds: merged into the row's
/// last span when they touch, so a later source sees the whole stretch taken.
fn widen(row: &mut Vec<(usize, usize)>, span: (usize, usize)) {
    match row.last_mut() {
        Some(last) if span.0 <= last.1 && span.1 >= last.0 => {
            *last = (last.0.min(span.0), last.1.max(span.1));
        }
        _ => row.push(span),
    }
}

/// The first row of `level` that `span` fits in, opening a new one if none
/// does. A row fits when `span` starts past its last span (0.9 checked that
/// first, without looking at earlier spans) or overlaps none of them. Past
/// [`MAX_SLOTS`] rows the first row is shared, to bound the level's height.
fn claim_row(level: &mut Vec<Vec<(usize, usize)>>, span: (usize, usize)) -> usize {
    let fits = |row: &Vec<(usize, usize)>| {
        row.last().is_some_and(|last| span.0 >= last.1)
            || !row
                .iter()
                .any(|&(start, end)| start < span.1 && end > span.0)
    };
    let row = match level.iter().position(fits) {
        Some(row) => row,
        None if level.len() < MAX_SLOTS => {
            level.push(Vec::new());
            level.len() - 1
        }
        None => 0,
    };
    level[row].push(span);
    row
}

/// How many borders open (`last == false`) or close at `level`, counting a
/// subgraph's nested ones on top of its own.
fn deepest_stack(graph: &Graph, nodes: &HashMap<&str, Placed>, level: usize, last: bool) -> usize {
    // `graph.subgraphs` lists nested subgraphs too, so every stack is found
    // from its outermost border; `stack_at` visits each subgraph's subtree once.
    graph
        .subgraphs
        .iter()
        .map(|sg| stack_at(graph, sg, nodes, level, last))
        .max()
        .unwrap_or(0)
}

/// Borders of `sg` and of the subgraphs inside it that open or close at `level`.
fn stack_at(
    graph: &Graph,
    sg: &Subgraph,
    nodes: &HashMap<&str, Placed>,
    level: usize,
    last: bool,
) -> usize {
    let inside = sg
        .subgraph_ids
        .iter()
        .filter_map(|id| graph.find_subgraph(id))
        .map(|child| stack_at(graph, child, nodes, level, last))
        .max()
        .unwrap_or(0);
    let levels = graph
        .subgraph_node_ids(sg)
        .into_iter()
        .filter_map(|id| nodes.get(id).map(|n| n.level));
    let edge = if last { levels.max() } else { levels.min() };
    inside + usize::from(edge == Some(level))
}

/// The cells a node covers along the flow, or `across` it.
fn extent(
    positions: &HashMap<String, (usize, usize)>,
    graph: &Graph,
    id: &str,
    across: bool,
) -> Option<(usize, usize)> {
    let &(col, row) = positions.get(id)?;
    let (start, size) = if graph.direction.is_horizontal() == across {
        (row, node_box_height(graph, id))
    } else {
        (col, node_box_width(graph, id))
    };
    Some((start, start + size))
}

/// The smallest extent covering all of `ids`.
fn hull<'a>(
    positions: &HashMap<String, (usize, usize)>,
    graph: &Graph,
    ids: impl IntoIterator<Item = &'a str>,
    across: bool,
) -> Option<(usize, usize)> {
    ids.into_iter()
        .filter_map(|id| extent(positions, graph, id, across))
        .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
}

/// Whether a node not in `inside` shares any of the flow that `span` covers.
/// Nodes only: a subgraph's border and title can reach further than its
/// members, which is why every move is also checked by [`move_across`].
fn any_level_with(
    positions: &HashMap<String, (usize, usize)>,
    graph: &Graph,
    span: (usize, usize),
    mut inside: impl FnMut(&str) -> bool,
) -> bool {
    graph.nodes.iter().any(|n| {
        !inside(&n.id)
            && extent(positions, graph, &n.id, false)
                .is_some_and(|at| at.0 < span.1 && span.0 < at.1)
    })
}

/// Median of the centres of `ids` across the flow.
pub(super) fn median_center<'a>(
    positions: &HashMap<String, (usize, usize)>,
    graph: &Graph,
    ids: impl IntoIterator<Item = &'a str>,
) -> Option<f64> {
    let mut centers: Vec<f64> = ids
        .into_iter()
        .filter_map(|id| extent(positions, graph, id, true))
        .map(|(start, end)| start as f64 + ((end - start).saturating_sub(1) as f64) / 2.0)
        .collect();
    centers.sort_by(f64::total_cmp);
    let mid = centers.len() / 2;
    match centers.len() {
        0 => None,
        n if n % 2 == 1 => Some(centers[mid]),
        _ => Some((centers[mid - 1] + centers[mid]) / 2.0),
    }
}

/// The other end of every edge at `id`, each once, self-edges left out.
pub(super) fn neighbors<'a>(graph: &'a Graph, id: &str) -> HashSet<&'a str> {
    graph
        .edges
        .iter()
        .filter(|e| e.from != e.to)
        .filter_map(|e| match id {
            _ if e.from == id => Some(e.to.as_str()),
            _ if e.to == id => Some(e.from.as_str()),
            _ => None,
        })
        .collect()
}

/// Where a node of `size` cells starts when its middle is at `center`.
pub(super) fn start_for_center(center: f64, size: usize) -> usize {
    (center - (size.saturating_sub(1) as f64) / 2.0)
        .round()
        .max(0.0) as usize
}

/// The rectangle of every subgraph, border included, with its members: what
/// a node outside it must stay clear of.
struct Blocks<'a> {
    blocks: Vec<(Rect, HashSet<&'a str>)>,
}

/// Left, top, right and bottom of a box; right and bottom exclusive.
type Rect = (usize, usize, usize, usize);

impl<'a> Blocks<'a> {
    fn of(positions: &HashMap<String, (usize, usize)>, graph: &'a Graph) -> Self {
        let blocks = compute_subgraph_bounds(graph, positions)
            .into_iter()
            .filter_map(|b| {
                let sg = graph.find_subgraph(&b.id)?;
                let rect = (b.col, b.row, b.col + b.width, b.row + b.height);
                Some((rect, graph.subgraph_node_ids(sg).into_iter().collect()))
            })
            .collect();
        Self { blocks }
    }

    /// Whether `id`, with its top-left corner at `at`, overlaps a subgraph it
    /// is not a member of.
    fn covers(&self, graph: &Graph, id: &str, at: (usize, usize)) -> bool {
        let (right, bottom) = (
            at.0 + node_box_width(graph, id),
            at.1 + node_box_height(graph, id),
        );
        self.blocks.iter().any(|((l, t, r, b), members)| {
            !members.contains(id) && at.0 < *r && *l < right && at.1 < *b && *t < bottom
        })
    }

    /// Every node that overlaps a subgraph it is not a member of.
    fn covered(
        &self,
        positions: &HashMap<String, (usize, usize)>,
        graph: &'a Graph,
    ) -> HashSet<&'a str> {
        let on_block = |id: &&str| {
            positions
                .get(*id)
                .is_some_and(|&at| self.covers(graph, id, at))
        };
        graph
            .nodes
            .iter()
            .map(|n| n.id.as_str())
            .filter(on_block)
            .collect()
    }
}

/// `at` with its cross-flow coordinate replaced.
fn across(graph: &Graph, at: (usize, usize), cross: usize) -> (usize, usize) {
    if graph.direction.is_horizontal() {
        (at.0, cross)
    } else {
        (cross, at.1)
    }
}

/// Move nodes across the flow, each to the start given, unless that leaves
/// any node on a subgraph it is not in and was clear of before. All or
/// nothing; returns whether they moved.
///
/// Subgraph rectangles are recomputed, because moving a member moves its
/// subgraph: use this for members, and [`Blocks::covers`] for nodes in none.
pub(super) fn move_across(
    positions: &mut HashMap<String, (usize, usize)>,
    graph: &Graph,
    moves: &[(&str, usize)],
) -> bool {
    let before = Blocks::of(positions, graph).covered(positions, graph);
    let undo: Vec<(&str, (usize, usize))> = moves
        .iter()
        .filter_map(|&(id, _)| positions.get(id).map(|&at| (id, at)))
        .collect();
    for &(id, cross) in moves {
        if let Some(at) = positions.get_mut(id) {
            *at = across(graph, *at, cross);
        }
    }
    let after = Blocks::of(positions, graph).covered(positions, graph);
    let clear = after.is_subset(&before);
    if !clear {
        for (id, at) in undo {
            if let Some(slot) = positions.get_mut(id) {
                *slot = at;
            }
        }
    }
    clear
}

/// The passes that move nodes across the flow. Loose nodes go first, so the
/// smoothing of single-node layers reads their final places. Entered blocks
/// follow, lining up with where smoothing left their sources. A block that
/// moved gets its single-node layers smoothed once more, against its new
/// place; a diagram where no block moves is smoothed once, as before 0.10.
pub(super) fn align(positions: &mut HashMap<String, (usize, usize)>, graph: &Graph) {
    align_loose_nodes(positions, graph);
    super::smooth_singleton_layers(positions, graph);
    if align_entered_subgraphs(positions, graph) {
        super::smooth_singleton_layers(positions, graph);
    }
}

/// Line lone nodes outside every subgraph up with what they connect to.
///
/// Since 0.10 `ascii-dag` compacts such nodes to the leading edge of the
/// canvas, which turns a straight chain leaving a subgraph into a staircase.
/// Subgraph members and layers with several nodes stay where the library put
/// them and anchor the rest, outwards from the anchors. A node whose place
/// in line is taken by a subgraph stays put and anchors like the others.
fn align_loose_nodes(positions: &mut HashMap<String, (usize, usize)>, graph: &Graph) {
    let mut loose = loose_nodes(positions, graph);
    if loose.is_empty() {
        return;
    }
    // Loose nodes are in no subgraph, so moving them moves no rectangle.
    let blocks = Blocks::of(positions, graph);
    let adjacent: HashMap<&str, HashSet<&str>> =
        loose.iter().map(|&id| (id, neighbors(graph, id))).collect();
    loop {
        let waiting: HashSet<&str> = loose.iter().copied().collect();
        let moves: Vec<(&str, f64)> = loose
            .iter()
            .filter_map(|&id| {
                let anchors = adjacent[id]
                    .iter()
                    .copied()
                    .filter(|n| !waiting.contains(n));
                median_center(positions, graph, anchors).map(|c| (id, c))
            })
            .collect();
        if moves.is_empty() {
            return;
        }
        loose.retain(|id| !moves.iter().any(|(moved, _)| moved == id));
        for (id, center) in moves {
            let Some(&at) = positions.get(id) else {
                continue;
            };
            let size = extent(positions, graph, id, true).map_or(0, |e| e.1 - e.0);
            let to = across(graph, at, start_for_center(center, size));
            if !blocks.covers(graph, id, to) {
                positions.insert(id.to_owned(), to);
            }
        }
    }
}

/// The nodes [`align_loose_nodes`] may move: outside every subgraph, alone in
/// their layer, and level with no subgraph, so no move lands on a border.
/// None at all in a diagram without subgraphs.
fn loose_nodes<'a>(positions: &HashMap<String, (usize, usize)>, graph: &'a Graph) -> Vec<&'a str> {
    let blocks: Vec<(usize, usize)> = graph
        .subgraphs
        .iter()
        .filter_map(|sg| hull(positions, graph, graph.subgraph_node_ids(sg), false))
        .collect();
    if blocks.is_empty() {
        return Vec::new();
    }
    // Every node's stretch of the flow, looked up once: the test below
    // compares each node with every other.
    let spans: Vec<(&str, (usize, usize))> = graph
        .nodes
        .iter()
        .filter_map(|n| Some((n.id.as_str(), extent(positions, graph, &n.id, false)?)))
        .collect();
    let level_with = |at: (usize, usize), other: (usize, usize)| at.0 < other.1 && other.0 < at.1;
    spans
        .iter()
        .filter(|(id, at)| {
            !blocks.iter().any(|&b| level_with(*at, b))
                && !spans
                    .iter()
                    .any(|(other, span)| other != id && level_with(*at, *span))
        })
        .map(|&(id, _)| id)
        .collect()
}

/// Shift a subgraph that edges only enter under the nodes they come from.
///
/// Since 0.10 `ascii-dag` packs such a block against the leading edge, which
/// drags every edge into it sideways. Only a block with no other node level
/// with it moves, as one piece, and only if that puts no node on a subgraph
/// it is not in. Blocks are taken in declaration order; a block inside
/// another moves only with a parent that qualifies, never on its own, since
/// the edges of its siblings leave it. Returns whether any block moved.
fn align_entered_subgraphs(positions: &mut HashMap<String, (usize, usize)>, graph: &Graph) -> bool {
    let mut moved = false;
    for sg in &graph.subgraphs {
        let inside: HashSet<&str> = graph.subgraph_node_ids(sg).into_iter().collect();
        let Some(shift) = shift_under_sources(positions, graph, &inside) else {
            continue;
        };
        let first = hull(positions, graph, inside.iter().copied(), true).map_or(0, |e| e.0);
        // Clamp the block, not each node, so it keeps its shape.
        let shift = shift.max(-(first as isize));
        let moves: Vec<(&str, usize)> = inside
            .iter()
            .filter_map(|&id| {
                let cross = extent(positions, graph, id, true)?.0;
                Some((id, cross.saturating_add_signed(shift)))
            })
            .collect();
        moved |= shift != 0 && move_across(positions, graph, &moves);
    }
    moved
}

/// How far the block `inside` has to move across the flow for the nodes its
/// incoming edges reach to sit under the nodes they leave. `None` if it may
/// not move or already sits there.
fn shift_under_sources(
    positions: &HashMap<String, (usize, usize)>,
    graph: &Graph,
    inside: &HashSet<&str>,
) -> Option<isize> {
    let (sources, entries) = edges_into(graph, inside)?;
    let span = hull(positions, graph, inside.iter().copied(), false)?;
    if any_level_with(positions, graph, span, |id| inside.contains(id)) {
        return None;
    }
    let from = median_center(positions, graph, sources)?;
    let (start, end) = hull(positions, graph, entries.iter().copied(), true)?;
    // Nudging a block that is already there only moves edges around.
    if (start as f64..end as f64).contains(&from) {
        return None;
    }
    let to = median_center(positions, graph, entries)?;
    Some((from - to).round() as isize)
}

/// The outside ends and inside ends of the edges entering `inside`, or `None`
/// if any edge leaves it.
fn edges_into<'a>(
    graph: &'a Graph,
    inside: &HashSet<&str>,
) -> Option<(HashSet<&'a str>, HashSet<&'a str>)> {
    let (mut sources, mut entries) = (HashSet::new(), HashSet::new());
    for edge in &graph.edges {
        let (from, to) = (edge.from.as_str(), edge.to.as_str());
        match (inside.contains(from), inside.contains(to)) {
            (true, false) => return None,
            (false, true) => {
                sources.insert(from);
                entries.insert(to);
            }
            _ => {}
        }
    }
    Some((sources, entries))
}

#[cfg(test)]
mod tests;
