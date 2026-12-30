//! Corrections to the positions `ascii-dag` returns, so that upgrading the
//! library past 0.9 does not move diagrams around. See
//! `docs/issues/layout-determinism.md`.

use std::collections::{HashMap, HashSet};

use crate::layout::layered::{node_box_height, node_box_width};
use crate::types::{Edge, Graph, Subgraph};

/// Rows a subgraph border takes before its first and after its last level.
const BORDER_BEFORE: usize = 3;
const BORDER_AFTER: usize = 2;
/// Most routing rows one level reserves.
const MAX_SLOTS: usize = 8;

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
        4
    } else {
        2
    };
    let levels = dummies.len();
    // A single level gets no border rows: the library reserved none.
    let border = |level: usize, last: bool| {
        if levels < 2 {
            return 0;
        }
        deepest_stack(graph, &graph.subgraphs, nodes, level, last)
    };
    let mut start = BORDER_BEFORE * border(0, false);
    let mut offsets = Vec::with_capacity(levels);
    for level in 0..levels {
        offsets.push(start);
        let size = nodes.values().filter(|n| n.level == level);
        let routing = slots[level].max(dummies[level]).saturating_sub(1);
        start += size.map(|n| n.flow_size).max().unwrap_or(1)
            + between_levels
            + routing
            + BORDER_AFTER * border(level, true)
            + BORDER_BEFORE * border(level + 1, false);
    }
    offsets
}

/// Routing rows each level needs: one per source whose edges would otherwise
/// run over each other on the way to a later level.
fn routing_slots(nodes: &HashMap<&str, Placed>, edges: &[&Edge], levels: usize) -> Vec<usize> {
    let mut slots: Vec<Vec<Vec<(usize, usize)>>> = vec![Vec::new(); levels];
    let mut sources = HashSet::new();
    for edge in edges {
        let (Some(a), Some(b)) = (nodes.get(edge.from.as_str()), nodes.get(edge.to.as_str()))
        else {
            continue;
        };
        let (x, y) = (a.cross + a.cross_size / 2, b.cross + b.cross_size / 2);
        let straight = x == y && b.level == a.level + 1;
        if b.level <= a.level || straight || !sources.insert(edge.from.as_str()) {
            continue;
        }
        let (lo, hi) = (x.min(y), x.max(y));
        let row = &mut slots[a.level];
        let full = row.len() >= MAX_SLOTS;
        let free = row.iter_mut().find(|used| {
            used.last().is_some_and(|last| lo >= last.1)
                || !used.iter().any(|&(s, e)| s < hi && e > lo)
        });
        match free {
            Some(used) => used.push((lo, hi)),
            None if full => row[0].push((lo, hi)),
            None => row.push(vec![(lo, hi)]),
        }
    }
    slots.iter().map(Vec::len).collect()
}

/// How many nested borders open (`last == false`) or close at `level`.
fn deepest_stack<'a>(
    graph: &'a Graph,
    subgraphs: impl IntoIterator<Item = &'a Subgraph>,
    nodes: &HashMap<&str, Placed>,
    level: usize,
    last: bool,
) -> usize {
    let mut deepest = 0;
    for sg in subgraphs {
        let children: Vec<&Subgraph> = sg
            .subgraph_ids
            .iter()
            .filter_map(|id| graph.find_subgraph(id))
            .collect();
        deepest = deepest.max(deepest_stack(
            graph,
            children.iter().copied(),
            nodes,
            level,
            last,
        ));
        let levels = members(graph, sg)
            .into_iter()
            .filter_map(|id| nodes.get(id).map(|n| n.level));
        let edge = if last { levels.max() } else { levels.min() };
        if edge == Some(level) {
            let inside = deepest_stack(graph, children, nodes, level, last);
            deepest = deepest.max(1 + inside);
        }
    }
    deepest
}

/// Every node of `sg`, including those of nested subgraphs.
fn members<'a>(graph: &'a Graph, sg: &'a Subgraph) -> Vec<&'a str> {
    let mut all: Vec<&str> = sg.node_ids.iter().map(String::as_str).collect();
    for child in sg
        .subgraph_ids
        .iter()
        .filter_map(|id| graph.find_subgraph(id))
    {
        all.extend(members(graph, child));
    }
    all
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
    flow_is_horizontal: bool,
) -> Option<f64> {
    let mut centers: Vec<f64> = ids
        .into_iter()
        .filter_map(|id| {
            let &(col, row) = positions.get(id)?;
            let (start, size) = if flow_is_horizontal {
                (row, node_box_height(graph, id))
            } else {
                (col, node_box_width(graph, id))
            };
            Some(start as f64 + (size.saturating_sub(1) as f64) / 2.0)
        })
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

/// Line lone nodes outside every subgraph up with what they connect to.
///
/// Since 0.10 `ascii-dag` compacts such nodes to the leading edge of the
/// canvas, which turns a straight chain leaving a subgraph into a staircase.
/// Subgraph members and layers with several nodes stay where the library put
/// them and anchor the rest, outwards from the anchors.
pub(super) fn align_loose_nodes(positions: &mut HashMap<String, (usize, usize)>, graph: &Graph) {
    let horizontal = graph.direction.is_horizontal();
    let mut loose = loose_nodes(positions, graph);
    loop {
        let moves: Vec<(&str, f64)> = loose
            .iter()
            .filter_map(|&id| {
                let anchors = neighbors(graph, id)
                    .into_iter()
                    .filter(|n| !loose.contains(n));
                median_center(positions, graph, anchors, horizontal).map(|c| (id, c))
            })
            .collect();
        if moves.is_empty() {
            return;
        }
        for (id, center) in moves {
            loose.retain(|other| *other != id);
            if let Some((col, row)) = positions.get_mut(id) {
                if horizontal {
                    *row = start_for_center(center, node_box_height(graph, id));
                } else {
                    *col = start_for_center(center, node_box_width(graph, id));
                }
            }
        }
    }
}

/// The nodes [`align_loose_nodes`] may move: outside every subgraph, alone in
/// their layer, and level with no subgraph, so no move lands on a border.
/// None at all in a diagram without subgraphs.
fn loose_nodes<'a>(positions: &HashMap<String, (usize, usize)>, graph: &'a Graph) -> Vec<&'a str> {
    let clusters: Vec<Vec<&str>> = graph
        .subgraphs
        .iter()
        .map(|sg| members(graph, sg))
        .collect();
    if clusters.is_empty() {
        return Vec::new();
    }
    let blocks: Vec<(usize, usize)> = clusters
        .iter()
        .filter_map(|ids| hull(positions, graph, ids.iter().copied(), false))
        .collect();
    graph
        .nodes
        .iter()
        .map(|n| n.id.as_str())
        .filter(|id| {
            let Some(at) = extent(positions, graph, id, false) else {
                return false;
            };
            !blocks.iter().any(|b| at.0 < b.1 && b.0 < at.1)
                && !any_level_with(positions, graph, at, |other| other == *id)
        })
        .collect()
}

/// Shift a subgraph that edges only enter under the nodes they come from.
///
/// Since 0.10 `ascii-dag` packs such a block against the leading edge, which
/// drags every edge into it sideways. Only a block with no other node level
/// with it moves, as one piece, so it cannot run into anything.
pub(super) fn align_entered_subgraphs(
    positions: &mut HashMap<String, (usize, usize)>,
    graph: &Graph,
) {
    let horizontal = graph.direction.is_horizontal();
    for sg in &graph.subgraphs {
        let inside: HashSet<&str> = members(graph, sg).into_iter().collect();
        let Some(shift) = shift_under_sources(positions, graph, &inside) else {
            continue;
        };
        let first = hull(positions, graph, inside.iter().copied(), true).map_or(0, |e| e.0);
        // Clamp the block, not each node, so it keeps its shape.
        let shift = shift.max(-(first as isize));
        for id in &inside {
            if let Some((col, row)) = positions.get_mut(*id) {
                let cross = if horizontal { row } else { col };
                *cross = cross.saturating_add_signed(shift);
            }
        }
    }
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
    let horizontal = graph.direction.is_horizontal();
    let from = median_center(positions, graph, sources, horizontal)?;
    let (start, end) = hull(positions, graph, entries.iter().copied(), true)?;
    // Nudging a block that is already there only moves edges around.
    if (start as f64..end as f64).contains(&from) {
        return None;
    }
    let to = median_center(positions, graph, entries, horizontal)?;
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
