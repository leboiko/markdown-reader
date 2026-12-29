//! Edge routing strategy layer.
//!
//! Provides a single entry point [`route_all`] that routes every edge in a
//! graph end-to-end with one A\* call per edge, preceded by two fast-path
//! checks:
//!
//! 1. **Straight route** — if every cell between source and target on the
//!    same row or column is free, draw the direct path in O(n) without
//!    running A\*.
//! 2. **L-route** — try both single-bend shapes (horizontal-first and
//!    vertical-first); return the one whose cells are cheaper (fewest
//!    obstacles), again without a full A\*.
//! 3. **A\* fallback** — for all other cases, delegate to
//!    [`Grid::route_edge`] / [`Grid::route_back_edge`], which run the full
//!    obstacle-aware pathfinder.
//!
//! Edges are routed in ascending Manhattan-distance order (shortest first).
//! This distributes short edges into clean channels before long edges need
//! to route around them, reducing avoidable crossings.
//!
//! LR/RL flowcharts with only plain arrows also prefer a horizontal stroke in
//! front of each tip. That preference is dropped for the whole diagram when it
//! would add four-way cells (see [`route_all`]).
//!
//! The output is a `Vec<Option<Vec<(usize, usize)>>>` indexed by the
//! **original** edge index from `graph.edges`, so downstream code can look up
//! `paths[edge_idx]` without any remapping.

use std::collections::HashMap;

use crate::layout::Grid;
use crate::layout::grid::{Attach, DIR_DOWN, DIR_LEFT, DIR_RIGHT, DIR_UP};
use crate::types::{Direction, EdgeEndpoint, EdgeStyle, Graph};

/// Fewest columns between the attach points for a tail to be worth forcing:
/// any closer and the turn hugs the source box, which looks detached.
const MIN_TAIL_COL_GAP: usize = 3;

/// Routed paths indexed by edge index.
type Paths = Vec<Option<Vec<(usize, usize)>>>;

/// The inputs shared by every routing pass over one diagram.
struct RouteRequest<'a> {
    graph: &'a Graph,
    attach_points: &'a [Option<(Attach, Attach)>],
    tip_for: &'a dyn Fn(usize) -> char,
    is_back: &'a dyn Fn(usize) -> bool,
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Route all edges in `graph` and return their pixel paths.
///
/// Edges are routed in ascending Manhattan-distance order. Each edge is tried
/// through three strategies in order: straight line, single-bend L, and
/// full A\* pathfinding.
///
/// Where [`supports_horizontal_tails`] holds, edges first prefer a horizontal
/// stroke in front of the tip. One edge cannot see that its tail will force a
/// *later* edge to cross it, so the finished diagram is judged as a whole: if
/// it has more four-way cells than routing without the preference, the
/// preference is discarded.
///
/// # Arguments
///
/// * `grid`          — the canvas; updated in-place as each edge is drawn.
/// * `graph`         — the parsed flowchart (used for `is_back_edge`
///   classification and edge ordering).
/// * `attach_points` — per-edge `(src, dst)` attach points as produced by
///   `compute_spread_attaches`; indexed by edge index. `None` entries are
///   skipped (missing position data for that edge).
/// * `tip_for`       — closure returning the arrow-tip character for edge `i`.
/// * `is_back`       — closure returning `true` when edge `i` is a back-edge.
///
/// # Returns
///
/// A `Vec` with one entry per edge in `graph.edges`. Each entry is:
/// - `Some(path)` — the routed pixel path, suitable for label placement and
///   style post-processing.
/// - `None` — edge had no valid attach point (node missing from positions).
pub(crate) fn route_all(
    grid: &mut Grid,
    graph: &Graph,
    attach_points: &[Option<(Attach, Attach)>],
    tip_for: impl Fn(usize) -> char,
    is_back: impl Fn(usize) -> bool,
) -> Paths {
    #[cfg(test)]
    tests::capture(grid, graph, attach_points, &tip_for, &is_back);
    let request = RouteRequest {
        graph,
        attach_points,
        tip_for: &tip_for,
        is_back: &is_back,
    };
    if supports_horizontal_tails(graph) {
        route_guarding_crossings(grid, &request)
    } else {
        route_pass(grid, &request, false)
    }
}

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

/// Route with the tail preference, falling back to routing without it when the
/// preference leaves more four-way cells. Ties keep the tails.
fn route_guarding_crossings(grid: &mut Grid, request: &RouteRequest) -> Paths {
    // The comparison pass needs the untouched canvas. Saving it and running the
    // preferred pass in place costs a single clone on the usual, kept, path.
    let untouched = grid.clone();
    let preferred = route_pass(grid, request, true);
    let preferred_crossings = count_four_way_cells(&preferred);
    if preferred_crossings == 0 {
        return preferred;
    }
    let mut plain_grid = untouched;
    let plain = route_pass(&mut plain_grid, request, false);
    if preferred_crossings <= count_four_way_cells(&plain) {
        return preferred;
    }
    *grid = plain_grid;
    plain
}

/// Count the cells whose paths together leave in all four directions: true
/// crossings, and corners sharing a cell that read the same (`┼`).
///
/// Counted from the paths rather than from glyphs, which node borders and
/// labels also use.
fn count_four_way_cells(paths: &[Option<Vec<(usize, usize)>>]) -> usize {
    const FOUR_WAY: u8 = DIR_UP | DIR_DOWN | DIR_LEFT | DIR_RIGHT;
    let mut used: HashMap<(usize, usize), u8> = HashMap::new();
    for step in paths.iter().flatten().flat_map(|p| p.windows(2)) {
        *used.entry(step[0]).or_default() |= direction_bit(step[0], step[1]);
        *used.entry(step[1]).or_default() |= direction_bit(step[1], step[0]);
    }
    used.values().filter(|&&dirs| dirs == FOUR_WAY).count()
}

/// Direction bit pointing from `from` towards its path neighbour `to`.
fn direction_bit(from: (usize, usize), to: (usize, usize)) -> u8 {
    if to.0 > from.0 {
        DIR_RIGHT
    } else if to.0 < from.0 {
        DIR_LEFT
    } else if to.1 > from.1 {
        DIR_DOWN
    } else {
        DIR_UP
    }
}

/// Route every edge once, drawing onto `grid`. `tails` turns the
/// horizontal-approach preference on for the edges that have room for it.
fn route_pass(grid: &mut Grid, request: &RouteRequest, tails: bool) -> Paths {
    let mut paths: Paths = vec![None; request.graph.edges.len()];

    // Route shortest edges first: fewer cells between endpoints means fewer
    // obstacles to compete with when claiming corridor space.
    for edge_idx in order_edges(request.graph, request.attach_points) {
        let Some(Some((src, dst))) = request.attach_points.get(edge_idx) else {
            continue;
        };
        let path = route_one(grid, request, edge_idx, (*src, *dst), tails);
        if let Some(p) = &path {
            anchor_source(grid, request.graph.direction, p);
        }
        paths[edge_idx] = path;
    }

    paths
}

/// Route one edge with the cheapest strategy that fits it.
fn route_one(
    grid: &mut Grid,
    request: &RouteRequest,
    edge_idx: usize,
    (src, dst): (Attach, Attach),
    tails: bool,
) -> Option<Vec<(usize, usize)>> {
    let horizontal_first = request.graph.direction.is_horizontal();
    let tip = (request.tip_for)(edge_idx);
    if (request.is_back)(edge_idx) {
        // Back-edges always use A* with high InnerArea cost to bias them
        // toward the perimeter corridor. The fast-path checks don't apply
        // because back-edges must avoid the diagram body.
        return grid.route_back_edge(src.col, src.row, dst.col, dst.row, horizontal_first, tip);
    }
    if let Some(p) = try_straight_route(grid, src, dst, horizontal_first, tip) {
        return Some(p);
    }
    let prefer_tail = tails
        && src.col.abs_diff(dst.col) >= MIN_TAIL_COL_GAP
        && isolated_corridor(edge_idx, src, dst, request.attach_points, request.is_back);
    try_l_route(grid, src, dst, horizontal_first, tip, prefer_tail)
        .or_else(|| try_u_route(grid, src, dst, tip))
        .or_else(|| grid.route_edge(src.col, src.row, dst.col, dst.row, horizontal_first, tip))
}

/// Source-attach: only for TD/BT layouts whose route turns sideways at the
/// source cell.
///
/// The cell at the route's first position renders from its direction bits. For
/// TD/BT layouts the source attach sits immediately below/above the box
/// (against a horizontal `─` border). When the route's first step is also
/// horizontal, the single-bit cell renders as `─`, which stacks confusingly
/// beside the box's `─` border — both look like horizontal segments at adjacent
/// rows. Adding the "back into box" UP/DOWN bit converts the cell to a corner
/// glyph (`└ ┘ ┌ ┐`) that visibly exits the box border.
///
/// Skipped for:
///   - vertical first steps (cell is `│`, sits cleanly next to any box wall —
///     no anchor needed)
///   - LR/RL layouts (the back-into-box bit would land on the same axis as the
///     route's first step, OR-ing into a visual no-op `─` while still polluting
///     the cell's direction bits, which subtly increases edge_occupied weight
///     for downstream L-route cost calculations and measurably worsens
///     crossings on dense LR graphs)
///
/// The 1.22.1 release added the anchor unconditionally, which produced spurious
/// corners (`│┐` `│┘`) on every edge with a vertical first step (back-edges,
/// mid-side attach points in LR layouts containing internal TB subgraphs).
fn anchor_source(grid: &mut Grid, direction: Direction, path: &[(usize, usize)]) {
    let [(c0, r0), (_, r1), ..] = *path else {
        return;
    };
    if r0 != r1 {
        return;
    }
    match direction {
        Direction::TopToBottom => grid.add_dirs(c0, r0, DIR_UP),
        Direction::BottomToTop => grid.add_dirs(c0, r0, DIR_DOWN),
        Direction::LeftToRight | Direction::RightToLeft => {}
    }
}

/// Whether the diagram as a whole may use the horizontal-approach preference:
/// LR/RL, no subgraphs, and only plain solid arrows.
///
/// Node shape does not matter: attach points sit outside the box for every
/// shape. Subgraphs and styled edges stay on the existing router because their
/// label placement is tuned to its paths (labels end up flush against dotted
/// lines or corners).
pub(crate) fn supports_horizontal_tails(graph: &Graph) -> bool {
    graph.direction.is_horizontal()
        && graph.subgraphs.is_empty()
        && graph.edges.iter().all(|e| {
            e.style == EdgeStyle::Solid
                && e.start == EdgeEndpoint::None
                && e.end == EdgeEndpoint::Arrow
        })
}

/// Whether no other forward edge competes for lanes inside this edge's
/// bounding rectangle, so moving its turn cannot push that edge into it.
///
/// Back-edges are ignored (they run around the perimeter). A longer incoming
/// edge from another layer can turn outside the rectangle if it enters the same
/// column on a separate row.
fn isolated_corridor(
    idx: usize,
    src: Attach,
    dst: Attach,
    points: &[Option<(Attach, Attach)>],
    is_back: impl Fn(usize) -> bool,
) -> bool {
    let (left, right) = min_max(src.col, dst.col);
    let (top, bottom) = min_max(src.row, dst.row);
    points.iter().enumerate().all(|(j, pair)| {
        let Some((a, b)) = pair else { return true };
        idx == j
            || is_back(j)
            || (b.col == dst.col
                && (a.col < left || a.col > right)
                && (b.row < top || b.row > bottom))
            || a.row.max(b.row) < top
            || a.row.min(b.row) > bottom
            || a.col.max(b.col) < left
            || a.col.min(b.col) > right
    })
}

/// Order edge indices by ascending Manhattan distance between their attach
/// points. Edges with no attach point (missing position data) are appended
/// last in declaration order.
///
/// Routing shortest-first opens clean corridors before long edges compete for
/// the same space, reducing unnecessary crossings.
fn order_edges(graph: &Graph, attach_points: &[Option<(Attach, Attach)>]) -> Vec<usize> {
    let n = graph.edges.len();
    let mut with_dist: Vec<(usize, usize)> = (0..n)
        .map(|i| {
            let dist = attach_points
                .get(i)
                .and_then(|p| p.as_ref())
                .map(|(src, dst)| src.col.abs_diff(dst.col) + src.row.abs_diff(dst.row))
                .unwrap_or(usize::MAX); // no attach → sort to end
            (i, dist)
        })
        .collect();
    // Stable sort preserves declaration order within same-distance ties.
    with_dist.sort_by_key(|&(_, d)| d);
    with_dist.into_iter().map(|(i, _)| i).collect()
}

/// Attempt a straight-line route between `src` and `dst`.
///
/// Succeeds when source and target share the same row OR the same column AND
/// every cell between them is free (not a `NodeBox`). When it succeeds the
/// path is drawn on the grid and returned. When it fails `None` is returned
/// and the grid is unchanged.
///
/// This avoids A\* for the common case of adjacent nodes in a well-spaced
/// layout where no obstacles fall on the direct line.
fn try_straight_route(
    grid: &mut Grid,
    src: Attach,
    dst: Attach,
    horizontal_first: bool,
    tip: char,
) -> Option<Vec<(usize, usize)>> {
    if src.col == dst.col {
        // Same column — try vertical straight line.
        let (r0, r1) = min_max(src.row, dst.row);
        if (r0..=r1).all(|r| !grid.is_node_box(src.col, r)) {
            return grid.route_edge(src.col, src.row, dst.col, dst.row, horizontal_first, tip);
        }
    } else if src.row == dst.row {
        // Same row — try horizontal straight line.
        let (c0, c1) = min_max(src.col, dst.col);
        if (c0..=c1).all(|c| !grid.is_node_box(c, src.row)) {
            return grid.route_edge(src.col, src.row, dst.col, dst.row, horizontal_first, tip);
        }
    }
    None
}

/// Attempt a single-bend L-shaped route between `src` and `dst`.
///
/// Tries both bend orientations (H-then-V and V-then-H) and returns the
/// route whose cells have the lowest total obstacle weight — i.e. the one
/// that crosses fewer existing edges or node boxes. Returns `None` if both
/// orientations have hard obstacles (NodeBox cells) blocking them.
///
/// The grid is updated only when a route is found and accepted.
///
/// `prefer_tail` asks for a horizontal stroke in front of the tip. It only
/// applies when the horizontal-first shape wins, and may move the bend or add
/// one, since the path then comes from A\* with the tail penalty.
fn try_l_route(
    grid: &mut Grid,
    src: Attach,
    dst: Attach,
    horizontal_first: bool,
    tip: char,
    prefer_tail: bool,
) -> Option<Vec<(usize, usize)>> {
    if src.col == dst.col || src.row == dst.row {
        // Degenerate L (already straight) — handled by try_straight_route or A*.
        return None;
    }

    // Two L-shape options. The corner cell of each:
    //   H-first (horizontal-then-vertical) → corner at (dst.col, src.row)
    //                                        → bend NEAR the SOURCE row.
    //   V-first (vertical-then-horizontal) → corner at (src.col, dst.row)
    //                                        → bend NEAR the TARGET row.
    //
    // For TB/BT flow we want the bend near the target so the source side
    // is a clean straight `│`, which makes the edge visibly continuous
    // out of the source box. Symmetrically for LR/RL we want the bend
    // near the target column, i.e. H-first. The `horizontal_first` flag
    // already captures this — it's `true` for LR/RL, `false` for TB/BT.
    let cost_hv = l_cost(grid, src, dst, true);
    let cost_vh = l_cost(grid, src, dst, false);

    let prefer_hv = match (cost_hv, cost_vh) {
        (None, None) => return None, // both blocked by hard obstacles
        (Some(_), None) => true,     // only H-bend clear
        (None, Some(_)) => false,    // only V-bend clear
        (Some(ch), Some(cv)) if ch != cv => ch < cv, // strictly cheaper wins
        (Some(_), Some(_)) => {
            // Tie — bend near the target. For TB/BT (`horizontal_first =
            // false`) that's V-first; for LR/RL (`horizontal_first = true`)
            // that's H-first. Either way `prefer_hv = horizontal_first`.
            horizontal_first
        }
    };
    if prefer_tail && prefer_hv {
        return grid.route_edge_with_tail(src.col, src.row, dst.col, dst.row, tip);
    }
    grid.route_edge(src.col, src.row, dst.col, dst.row, prefer_hv, tip)
}

/// Compute the soft-obstacle weight of an L-shaped path.
///
/// Returns `None` if any cell on the two segments is a `NodeBox` (hard
/// obstacle). Returns `Some(total_cost)` otherwise, where `total_cost`
/// counts soft-obstacle crossings (existing edges) along both segments.
///
/// `hv_first = true` → horizontal then vertical (corner at `(dst.col, src.row)`).
/// `hv_first = false` → vertical then horizontal (corner at `(src.col, dst.row)`).
fn l_cost(grid: &Grid, src: Attach, dst: Attach, hv_first: bool) -> Option<u32> {
    let (corner_c, corner_r) = if hv_first {
        (dst.col, src.row)
    } else {
        (src.col, dst.row)
    };

    let mut cost = 0u32;

    // First segment: src → corner.
    let (c0, c1) = if hv_first {
        min_max(src.col, corner_c)
    } else {
        (src.col, src.col)
    };
    let (r0, r1) = if hv_first {
        (src.row, src.row)
    } else {
        min_max(src.row, corner_r)
    };
    for c in c0..=c1 {
        for r in r0..=r1 {
            if grid.is_node_box(c, r) && !(c == dst.col && r == dst.row) {
                return None;
            }
            cost += grid.edge_occupied_cost(c, r);
        }
    }

    // Second segment: corner → dst.
    let (c0, c1) = if hv_first {
        (corner_c, corner_c)
    } else {
        min_max(corner_c, dst.col)
    };
    let (r0, r1) = if hv_first {
        min_max(corner_r, dst.row)
    } else {
        (dst.row, dst.row)
    };
    for c in c0..=c1 {
        for r in r0..=r1 {
            if grid.is_node_box(c, r) && !(c == dst.col && r == dst.row) {
                return None;
            }
            cost += grid.edge_occupied_cost(c, r);
        }
    }

    Some(cost)
}

/// Attempt a U-shaped route for LR forward edges when both L-routes are blocked.
///
/// Activates only when:
/// 1. Both L-route orientations returned `None` (NodeBox obstacle on both L-corners).
/// 2. The flow is left-to-right (`src.col < dst.col`).
///
/// Produces a 4-segment (at most) path that bypasses the blocking obstacle by
/// routing DOWNWARD below it rather than letting A\* escape upward over the top
/// of the diagram:
///
/// ```text
///   src ──┐
///         │
///   ┌─────┘   ← below_row, free horizontal corridor
///   └──────── dst
/// ```
///
/// The search sweeps `turn_col` from `src.col` rightward and `below_row`
/// downward from `max(src.row, dst.row) + 1` until it finds a combination
/// where all four segments (H → V → H → V) are free of `NodeBox` cells.  If
/// no combination is found within the grid bounds, returns `None` and A\* runs
/// as the fallback.
fn try_u_route(
    grid: &mut Grid,
    src: Attach,
    dst: Attach,
    tip: char,
) -> Option<Vec<(usize, usize)>> {
    // Only applies to left-to-right forward edges.
    if src.col >= dst.col {
        return None;
    }

    let grid_h = grid.rows();

    // Sweep below_row first (outer), turn_col second (inner) so we find the
    // shallowest bypass first — stays visually compact.
    let below_start = src.row.max(dst.row).saturating_add(1);
    for below_row in below_start..grid_h {
        for turn_col in src.col.saturating_add(1)..dst.col {
            if u_route_clear(grid, src, dst, turn_col, below_row) {
                let path = build_u_path(src, dst, turn_col, below_row);
                return grid.draw_path(path, tip);
            }
        }
    }
    None
}

/// Return `true` when the 4-segment U-route through `(turn_col, below_row)`
/// does not pass through any `NodeBox` cell (excluding the destination cell
/// itself, which is a node border and is always treated as reachable).
fn u_route_clear(grid: &Grid, src: Attach, dst: Attach, turn_col: usize, below_row: usize) -> bool {
    // Segment 1 — horizontal from src to (turn_col, src.row).
    let (c0, c1) = min_max(src.col, turn_col);
    for c in c0..=c1 {
        if grid.is_node_box(c, src.row) {
            return false;
        }
    }
    // Segment 2 — vertical from (turn_col, src.row) to (turn_col, below_row).
    let (r0, r1) = min_max(src.row, below_row);
    for r in r0..=r1 {
        if grid.is_node_box(turn_col, r) {
            return false;
        }
    }
    // Segment 3 — horizontal from (turn_col, below_row) to (dst.col, below_row).
    let (c0, c1) = min_max(turn_col, dst.col);
    for c in c0..=c1 {
        if grid.is_node_box(c, below_row) {
            return false;
        }
    }
    // Segment 4 — vertical from (dst.col, below_row) to dst.  The dst cell
    // itself is the arrow-tip node border — treat it as reachable.
    let (r0, r1) = min_max(below_row, dst.row);
    for r in r0..r1 {
        if grid.is_node_box(dst.col, r) {
            return false;
        }
    }
    true
}

/// Build the flat waypoint list for a U-route through `(turn_col, below_row)`.
///
/// Preconditions guaranteed by `try_u_route`:
/// - `src.col <= turn_col < dst.col`   → seg 1 goes right, seg 3 goes right
/// - `below_row > max(src.row, dst.row)` → seg 2 goes down, seg 4 goes up
fn build_u_path(
    src: Attach,
    dst: Attach,
    turn_col: usize,
    below_row: usize,
) -> Vec<(usize, usize)> {
    let mut path: Vec<(usize, usize)> = Vec::new();
    // Seg 1: right along src.row from src.col to turn_col (inclusive).
    for c in src.col..=turn_col {
        path.push((c, src.row));
    }
    // Seg 2: down from src.row+1 to below_row at turn_col.
    for r in (src.row + 1)..=below_row {
        path.push((turn_col, r));
    }
    // Seg 3: right from turn_col+1 to dst.col at below_row.
    for c in (turn_col + 1)..=dst.col {
        path.push((c, below_row));
    }
    // Seg 4: up from below_row-1 to dst.row at dst.col.
    for r in (dst.row..below_row).rev() {
        path.push((dst.col, r));
    }
    path
}

/// Sort two values into `(min, max)` order.
fn min_max(a: usize, b: usize) -> (usize, usize) {
    if a <= b { (a, b) } else { (b, a) }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Direction, Edge, Graph, Node, NodeShape, Subgraph};
    use std::cell::RefCell;

    /// What a real render handed to [`route_all`], so a test can re-route the
    /// same canvas with the preference forced on or off.
    struct Captured {
        grid: Grid,
        graph: Graph,
        attach_points: Vec<Option<(Attach, Attach)>>,
        tips: Vec<char>,
        back: Vec<bool>,
    }

    thread_local! {
        static LAST_INPUT: RefCell<Option<Captured>> = const { RefCell::new(None) };
    }

    pub(super) fn capture(
        grid: &Grid,
        graph: &Graph,
        attach_points: &[Option<(Attach, Attach)>],
        tip_for: &dyn Fn(usize) -> char,
        is_back: &dyn Fn(usize) -> bool,
    ) {
        let edges = 0..graph.edges.len();
        LAST_INPUT.set(Some(Captured {
            grid: grid.clone(),
            graph: graph.clone(),
            attach_points: attach_points.to_vec(),
            tips: edges.clone().map(tip_for).collect(),
            back: edges.map(is_back).collect(),
        }));
    }

    impl Captured {
        fn from_render(source: &str) -> Self {
            LAST_INPUT.set(None);
            crate::render(source).expect("fixture renders");
            LAST_INPUT.take().expect("render routes a flowchart")
        }

        /// Paths from one unguarded pass.
        fn pass(&self, tails: bool) -> Paths {
            let request = RouteRequest {
                graph: &self.graph,
                attach_points: &self.attach_points,
                tip_for: &|i| self.tips[i],
                is_back: &|i| self.back[i],
            };
            route_pass(&mut self.grid.clone(), &request, tails)
        }

        /// Paths and canvas from the real, guarded entry point.
        fn guarded(&self) -> (Paths, String) {
            let mut grid = self.grid.clone();
            let paths = route_all(
                &mut grid,
                &self.graph,
                &self.attach_points,
                |i| self.tips[i],
                |i| self.back[i],
            );
            (paths, grid.render())
        }

        /// Four-way cells as `(with preference, without, chosen)`.
        fn crossings(&self) -> (usize, usize, usize) {
            (
                count_four_way_cells(&self.pass(true)),
                count_four_way_cells(&self.pass(false)),
                count_four_way_cells(&self.guarded().0),
            )
        }
    }

    const ADDS_CROSSING_RL: &str = "flowchart RL
N0n(N0n)
N1n(N1n)
N2n(N2n)
N3n[N3n]
N4n[(N4n)]
N5n{N5n}
N6n[(N6n)]
N0n -->|aaa| N5n
N0n --> N2n
N2n -->|bbb| N1n
N0n --> N1n
N2n -->|ccccccc| N3n
N3n --> N5n
N3n --> N0n";

    const ADDS_CROSSING_LR: &str = "flowchart LR
N0n[(N0n)]
N1n{N1n}
N2n{N2n}
N3n[(N3n)]
N4n{N4n}
N5n[(N5n)]
N3n -->|aa| N4n
N2n -->|bbbb| N3n
N1n -->|cc| N4n
N0n -->|ddd| N1n
N3n --> N5n
N1n -->|eeeee| N3n
N0n -->|ffffffff| N4n";

    #[test]
    fn crossing_guard_drops_a_preference_that_adds_crossings() {
        // Four-way cells as observed `(with preference, without)`.
        for (source, counts) in [(ADDS_CROSSING_RL, (2, 1)), (ADDS_CROSSING_LR, (2, 1))] {
            let input = Captured::from_render(source);
            let (preferred, plain, chosen) = input.crossings();
            assert_eq!((preferred, plain), counts, "{source}");
            assert_eq!(chosen, plain, "{source}");
            // Grid and paths must come from the same pass.
            let (paths, canvas) = input.guarded();
            assert_eq!(paths, input.pass(false), "{source}");
            let mut expected = input.grid.clone();
            let request = RouteRequest {
                graph: &input.graph,
                attach_points: &input.attach_points,
                tip_for: &|i| input.tips[i],
                is_back: &|i| input.back[i],
            };
            route_pass(&mut expected, &request, false);
            assert_eq!(canvas, expected.render(), "{source}");
        }
    }

    #[test]
    fn crossing_guard_keeps_a_preference_that_adds_no_crossing() {
        let input = Captured::from_render(
            "flowchart LR
N0 --> N1
N2 --> N0
N2 --> N4
N4 --> N0
N1 --> N2",
        );
        let (preferred, plain, chosen) = input.crossings();
        assert_eq!((preferred, plain, chosen), (1, 1, 1));
        let paths = input.guarded().0;
        assert_eq!(paths, input.pass(true));
        assert_ne!(paths, input.pass(false), "the preference must matter here");
    }

    #[test]
    fn four_way_counter_sees_a_straight_crossing() {
        let across = Some(vec![(0, 1), (1, 1), (2, 1)]);
        let down = Some(vec![(1, 0), (1, 1), (1, 2)]);
        assert_eq!(count_four_way_cells(&[across, None, down]), 1);
    }

    #[test]
    fn four_way_counter_sees_two_corners_sharing_a_cell() {
        let left_then_up = Some(vec![(0, 1), (1, 1), (1, 0)]);
        let down_then_right = Some(vec![(1, 2), (1, 1), (2, 1)]);
        assert_eq!(count_four_way_cells(&[left_then_up, down_then_right]), 1);
    }

    #[test]
    fn four_way_counter_ignores_t_junctions_and_overlaps() {
        let across = Some(vec![(0, 1), (1, 1), (2, 1)]);
        let branch = Some(vec![(1, 1), (1, 2)]);
        assert_eq!(count_four_way_cells(&[across.clone(), branch]), 0);
        assert_eq!(count_four_way_cells(&[across.clone(), across]), 0);
    }

    #[test]
    fn four_way_counter_gives_path_ends_only_one_direction() {
        // Three arms meet where one path starts: still three directions.
        let through = Some(vec![(1, 0), (1, 1), (1, 2)]);
        let starts = Some(vec![(1, 1), (2, 1)]);
        assert_eq!(count_four_way_cells(&[through.clone(), starts.clone()]), 0);
        // The fourth arm ending there completes the cell.
        let ends = Some(vec![(0, 1), (1, 1)]);
        assert_eq!(count_four_way_cells(&[through, starts, ends]), 1);
        assert_eq!(count_four_way_cells(&[None, Some(vec![(3, 3)])]), 0);
    }

    /// A graph the gate accepts, to be broken one condition at a time.
    fn plain_arrows(direction: Direction) -> Graph {
        let mut g = Graph::new(direction);
        g.edges.push(Edge::new("A", "B", None));
        g.edges.push(Edge::new("A", "C", None));
        g
    }

    #[test]
    fn tail_gate_accepts_plain_horizontal_graphs() {
        for direction in [Direction::LeftToRight, Direction::RightToLeft] {
            assert!(supports_horizontal_tails(&plain_arrows(direction)));
        }
    }

    #[test]
    fn tail_gate_rejects_each_broken_condition() {
        let rejects = |name: &str, break_it: fn(&mut Graph)| {
            let mut g = plain_arrows(Direction::LeftToRight);
            break_it(&mut g);
            assert!(!supports_horizontal_tails(&g), "accepted {name}");
        };
        rejects("top-down", |g| g.direction = Direction::TopToBottom);
        rejects("bottom-up", |g| g.direction = Direction::BottomToTop);
        rejects("subgraph", |g| g.subgraphs.push(Subgraph::new("S", "S")));
        // Only the second edge is changed: every edge must be checked.
        rejects("dotted", |g| g.edges[1].style = EdgeStyle::Dotted);
        rejects("thick", |g| g.edges[1].style = EdgeStyle::Thick);
        rejects("start arrow", |g| g.edges[1].start = EdgeEndpoint::Arrow);
        rejects("no end arrow", |g| g.edges[1].end = EdgeEndpoint::None);
        rejects("circle end", |g| g.edges[1].end = EdgeEndpoint::Circle);
    }

    fn pair(a: (usize, usize), b: (usize, usize)) -> Option<(Attach, Attach)> {
        let at = |(col, row)| Attach { col, row };
        Some((at(a), at(b)))
    }

    /// Whether the edge (10,5)→(20,10) stays isolated next to `other`.
    fn isolated_beside(other: Option<(Attach, Attach)>, other_is_back: bool) -> bool {
        let mine = pair((10, 5), (20, 10));
        let (src, dst) = mine.expect("pair is Some");
        isolated_corridor(0, src, dst, &[mine, other], |j| j == 1 && other_is_back)
    }

    #[test]
    fn corridor_is_shared_with_an_overlapping_forward_edge() {
        assert!(!isolated_beside(pair((12, 6), (18, 8)), false));
    }

    #[test]
    fn corridor_ignores_itself_missing_edges_and_back_edges() {
        assert!(isolated_beside(None, false));
        assert!(isolated_beside(pair((12, 6), (18, 8)), true));
    }

    #[test]
    fn corridor_ignores_edges_wholly_outside_on_any_side() {
        for (side, other) in [
            ("above", pair((12, 0), (18, 4))),
            ("below", pair((12, 11), (18, 14))),
            ("left", pair((0, 6), (9, 8))),
            ("right", pair((21, 6), (30, 8))),
        ] {
            assert!(isolated_beside(other, false), "{side}");
        }
    }

    #[test]
    fn corridor_allows_a_longer_edge_into_the_same_column_on_another_row() {
        // Starts left of the rectangle and enters the target column below it.
        assert!(isolated_beside(pair((0, 7), (20, 12)), false));
        // Same, but entering a row inside the rectangle: they compete.
        assert!(!isolated_beside(pair((0, 7), (20, 8)), false));
        // Starting inside the rectangle's columns: they compete too.
        assert!(!isolated_beside(pair((12, 7), (20, 12)), false));
    }

    /// Construct a minimal two-node LR graph with one edge.
    fn two_node_lr() -> (Graph, Vec<Option<(Attach, Attach)>>) {
        let mut g = Graph::new(Direction::LeftToRight);
        g.nodes.push(Node::new("A", "A", NodeShape::Rectangle));
        g.nodes.push(Node::new("B", "B", NodeShape::Rectangle));
        g.edges.push(Edge::new("A", "B", None));
        // Manually craft attach points: A exits at (7,1), B enters at (9,1).
        let attaches = vec![Some((Attach { col: 7, row: 1 }, Attach { col: 9, row: 1 }))];
        (g, attaches)
    }

    #[test]
    fn route_all_straight_line_uses_fast_path() {
        let (g, attaches) = two_node_lr();
        let mut grid = Grid::new(20, 5);
        let paths = route_all(
            &mut grid,
            &g,
            &attaches,
            |_| crate::layout::grid::arrow::RIGHT,
            |_| false,
        );
        assert_eq!(paths.len(), 1);
        // A horizontal straight route returns a path from col 7 to col 9.
        let path = paths[0].as_ref().expect("expected a routed path");
        assert_eq!(path.first(), Some(&(7, 1)));
        assert_eq!(path.last(), Some(&(9, 1)));
    }

    #[test]
    fn route_all_back_edge_skips_fast_paths() {
        // Source is to the right of destination → back-edge.
        let mut g = Graph::new(Direction::LeftToRight);
        g.nodes.push(Node::new("A", "A", NodeShape::Rectangle));
        g.nodes.push(Node::new("B", "B", NodeShape::Rectangle));
        g.edges.push(Edge::new("B", "A", None));
        // Dst is left of src → back-edge in LR flow.
        let attaches = vec![Some((Attach { col: 7, row: 3 }, Attach { col: 2, row: 3 }))];
        let mut grid = Grid::new(30, 10);
        let paths = route_all(
            &mut grid,
            &g,
            &attaches,
            |_| crate::layout::grid::arrow::LEFT,
            |_| true, // caller says it's a back-edge
        );
        // Must produce a path (A* back-edge routing can always find one in a
        // 30x10 grid with no obstacles).
        assert!(paths[0].is_some(), "back-edge should produce a path");
    }

    #[test]
    fn route_all_l_route_single_bend_with_obstacle() {
        // Source at (0,0), destination at (4,2): no straight route possible.
        // Block the V-then-H corner at (0,2) so the H-then-V route is cheaper.
        // With one corner blocked, try_l_route returns the clear orientation.
        let mut g = Graph::new(Direction::LeftToRight);
        g.nodes.push(Node::new("A", "A", NodeShape::Rectangle));
        g.nodes.push(Node::new("B", "B", NodeShape::Rectangle));
        g.edges.push(Edge::new("A", "B", None));
        let attaches = vec![Some((Attach { col: 0, row: 0 }, Attach { col: 4, row: 2 }))];
        let mut grid = Grid::new(10, 5);
        // Block the VH corner (src.col, dst.row) = (0, 2) to force HV route.
        grid.mark_node_box(0, 2, 1, 1);
        let paths = route_all(
            &mut grid,
            &g,
            &attaches,
            |_| crate::layout::grid::arrow::RIGHT,
            |_| false,
        );
        let path = paths[0].as_ref().expect("expected a routed path");
        // Path starts at (0,0) and ends at (4,2).
        assert_eq!(path.first(), Some(&(0, 0)));
        assert_eq!(path.last(), Some(&(4, 2)));
        // At least 3 cells: start, one bend, end.
        assert!(path.len() >= 3, "L-path should have at least 3 cells");
    }

    #[test]
    fn route_all_astar_fallback_detours_around_obstacle() {
        // Put a NodeBox obstacle at the corner of the preferred L-shape,
        // forcing the router past try_straight and try_l into A*.
        let mut g = Graph::new(Direction::LeftToRight);
        g.nodes.push(Node::new("A", "A", NodeShape::Rectangle));
        g.nodes.push(Node::new("B", "B", NodeShape::Rectangle));
        g.edges.push(Edge::new("A", "B", None));
        let src = Attach { col: 0, row: 0 };
        let dst = Attach { col: 5, row: 2 };
        let attaches = vec![Some((src, dst))];
        let mut grid = Grid::new(10, 5);
        // Block both L-corners: (5,0) and (0,2).
        grid.mark_node_box(5, 0, 1, 1);
        grid.mark_node_box(0, 2, 1, 1);
        let paths = route_all(
            &mut grid,
            &g,
            &attaches,
            |_| crate::layout::grid::arrow::RIGHT,
            |_| false,
        );
        let path = paths[0].as_ref().expect("A* must find a path");
        assert_eq!(path.first(), Some(&(0, 0)));
        assert_eq!(path.last(), Some(&(5, 2)));
    }

    #[test]
    fn route_all_stable_indexing_multi_edge() {
        // Three edges; middle one has no attach point (None).
        // Result must have 3 slots indexed by original edge index.
        let mut g = Graph::new(Direction::LeftToRight);
        g.nodes.push(Node::new("A", "A", NodeShape::Rectangle));
        g.nodes.push(Node::new("B", "B", NodeShape::Rectangle));
        g.nodes.push(Node::new("C", "C", NodeShape::Rectangle));
        g.edges.push(Edge::new("A", "B", None));
        g.edges.push(Edge::new("B", "C", None));
        g.edges.push(Edge::new("A", "C", None));
        let attaches = vec![
            Some((Attach { col: 0, row: 0 }, Attach { col: 4, row: 0 })),
            None, // missing positions for B→C
            Some((Attach { col: 0, row: 0 }, Attach { col: 8, row: 0 })),
        ];
        let mut grid = Grid::new(15, 5);
        let paths = route_all(
            &mut grid,
            &g,
            &attaches,
            |_| crate::layout::grid::arrow::RIGHT,
            |_| false,
        );
        assert_eq!(paths.len(), 3);
        assert!(paths[0].is_some());
        assert!(paths[1].is_none(), "None attach must yield None path");
        assert!(paths[2].is_some());
    }

    #[test]
    fn order_edges_ascending_distance() {
        let mut g = Graph::new(Direction::LeftToRight);
        g.nodes.push(Node::new("A", "A", NodeShape::Rectangle));
        g.nodes.push(Node::new("B", "B", NodeShape::Rectangle));
        g.nodes.push(Node::new("C", "C", NodeShape::Rectangle));
        g.edges.push(Edge::new("A", "C", None)); // long edge (dist=8)
        g.edges.push(Edge::new("A", "B", None)); // short edge (dist=4)
        let attaches = vec![
            Some((Attach { col: 0, row: 0 }, Attach { col: 8, row: 0 })), // edge 0: dist 8
            Some((Attach { col: 0, row: 0 }, Attach { col: 4, row: 0 })), // edge 1: dist 4
        ];
        let order = order_edges(&g, &attaches);
        // Shorter edge (idx 1) must come before longer edge (idx 0).
        let pos_short = order.iter().position(|&i| i == 1).unwrap();
        let pos_long = order.iter().position(|&i| i == 0).unwrap();
        assert!(
            pos_short < pos_long,
            "short edge should route before long edge"
        );
    }

    #[test]
    fn order_edges_no_attach_sorted_last() {
        let mut g = Graph::new(Direction::LeftToRight);
        g.nodes.push(Node::new("A", "A", NodeShape::Rectangle));
        g.nodes.push(Node::new("B", "B", NodeShape::Rectangle));
        g.edges.push(Edge::new("A", "B", None));
        g.edges.push(Edge::new("A", "B", None));
        let attaches = vec![
            None,                                                         // no attach
            Some((Attach { col: 0, row: 0 }, Attach { col: 4, row: 0 })), // dist 4
        ];
        let order = order_edges(&g, &attaches);
        let pos_none = order.iter().position(|&i| i == 0).unwrap();
        let pos_some = order.iter().position(|&i| i == 1).unwrap();
        assert!(pos_some < pos_none, "edge with no attach should sort last");
    }

    /// Reproduces the B3 bug scenario: an LR forward edge from App to PostgreSQL
    /// where both L-route orientations are blocked by a NodeBox obstacle
    /// (representing RabbitMQ) sitting at the same row as the source exit.
    ///
    /// Layout:
    /// - App   : cols 0–6, rows 2–4 (NodeBox)
    /// - Rabbit: cols 9–17, rows 2–4 (NodeBox — blocks both L-corners)
    /// - Src   : attach at (7, 2) — top exit of App in spread order
    /// - Dst   : attach at (18, 3) — middle entry of PostgreSQL
    ///
    /// The H-first L-corner (18, 2) is inside the NodeBox of Rabbit → blocked.
    /// The V-first L-corner (7, 3) is free, but the horizontal segment at row 3
    /// from col 7 to col 18 passes through Rabbit's NodeBox → blocked.
    ///
    /// Expected: try_u_route finds a clean path going DOWN below row 4 and
    /// looping below the obstacle. The result must:
    /// 1. Be Some (a path was found).
    /// 2. Not contain any cell that lies inside App's NodeBox (cols 0–6, rows 2–4).
    /// 3. Not contain any cell inside Rabbit's NodeBox (cols 9–17, rows 2–4).
    /// 4. Contain at least one cell whose row is strictly greater than 4 (goes below
    ///    the obstacle) — confirming U-shape, not a top-wrap.
    #[test]
    fn forward_edge_uses_u_route_when_l_routes_blocked() {
        let mut g = Graph::new(Direction::LeftToRight);
        g.nodes.push(Node::new("App", "App", NodeShape::Rectangle));
        g.nodes
            .push(Node::new("PostgreSQL", "PostgreSQL", NodeShape::Rectangle));
        g.edges.push(Edge::new("App", "PostgreSQL", None));

        // Src exits from App's top spread row at (7, 2); dst enters PostgreSQL at (18, 3).
        let src = Attach { col: 7, row: 2 };
        let dst = Attach { col: 18, row: 3 };
        let attaches = vec![Some((src, dst))];

        // Grid large enough for a down-and-around route (10 rows).
        let mut grid = Grid::new(25, 10);

        // App bounding box: cols 0–6, rows 2–4.
        grid.mark_node_box(0, 2, 7, 3);
        // RabbitMQ bounding box: cols 9–17, rows 2–4 — blocks both L-routes.
        // H-first corner at (18, 2): passes through cols 9–17 row 2 → NodeBox.
        // V-first corner at (7, 3): horizontal at row 3 from col 7 to col 18 →
        //   passes through cols 9–17 → NodeBox.
        grid.mark_node_box(9, 2, 9, 3);

        let paths = route_all(
            &mut grid,
            &g,
            &attaches,
            |_| crate::layout::grid::arrow::RIGHT,
            |_| false,
        );

        let path = paths[0].as_ref().expect("expected a path for the LR edge");

        // Must start at the source exit and end at the destination.
        assert_eq!(
            path.first(),
            Some(&(src.col, src.row)),
            "path must start at source exit"
        );
        assert_eq!(
            path.last(),
            Some(&(dst.col, dst.row)),
            "path must end at destination"
        );

        // Must not pass through the App NodeBox (cols 0–6, rows 2–4).
        for &(c, r) in path.iter() {
            assert!(
                !(c <= 6 && (2..=4).contains(&r)),
                "path must not enter App's bounding box at ({c}, {r})"
            );
        }

        // Must not pass through Rabbit's NodeBox (cols 9–17, rows 2–4).
        for &(c, r) in path.iter() {
            assert!(
                !((9..=17).contains(&c) && (2..=4).contains(&r)),
                "path must not enter obstacle's bounding box at ({c}, {r})"
            );
        }

        // Must contain at least one cell below row 4 — confirms U-route used the
        // below-obstacle corridor rather than escaping upward over the top.
        assert!(
            path.iter().any(|&(_, r)| r > 4),
            "U-route must descend below the obstacle (row > 4); path stayed at or above the obstacle"
        );
    }
}
