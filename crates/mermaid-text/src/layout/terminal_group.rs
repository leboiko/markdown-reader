//! Repair a flat terminal cluster only when the global ranking interleaves
//! its bounding box with unrelated nodes. Keep the normal layout otherwise.
use super::layered::{LayoutConfig, node_box_height, node_box_width};
use super::subgraph::{SG_BORDER_PAD, SubgraphBounds, compute_subgraph_bounds};
use super::sugiyama::sugiyama_layout;
use crate::types::{Direction, Graph};
use std::collections::{HashMap, HashSet};
use unicode_width::UnicodeWidthStr;

type Positions = HashMap<String, (usize, usize)>;

pub(crate) fn separate(
    graph: &Graph,
    config: &LayoutConfig,
    positions: &Positions,
    bounds: &SubgraphBounds,
) -> Option<(Positions, SubgraphBounds)> {
    let [group] = graph.subgraphs.as_slice() else {
        return None;
    };
    if graph.direction != Direction::TopToBottom
        || group.direction.is_some()
        || !group.subgraph_ids.is_empty()
    {
        return None;
    }
    let inside: HashSet<_> = group.node_ids.iter().collect();
    if !positions.iter().any(|(id, &(x, y))| {
        !inside.contains(id)
            && x < bounds.col + bounds.width
            && x + node_box_width(graph, id) > bounds.col
            && y < bounds.row + bounds.height
            && y + node_box_height(graph, id) > bounds.row
    }) {
        return None;
    }

    // A single unlabelled bridge can use a straight corridor. Multiple
    // bridges, feedback and group endpoints need compound edge routing.
    let mut bridge = None;
    for edge in &graph.edges {
        if !positions.contains_key(&edge.from) || !positions.contains_key(&edge.to) {
            return None;
        }
        if inside.contains(&edge.from) != inside.contains(&edge.to) {
            if bridge.is_some() || inside.contains(&edge.from) || edge.label.is_some() {
                return None;
            }
            bridge = Some(edge);
        }
    }
    let component = |member| {
        // Copy only the topology for ranking. Render with the original graph
        // so edge indices, styles, and labels still refer to their inputs.
        let mut part = Graph::new(graph.direction);
        part.nodes = graph
            .nodes
            .iter()
            .filter(|node| inside.contains(&node.id) == member)
            .cloned()
            .collect();
        part.edges = graph
            .edges
            .iter()
            .filter(|edge| {
                inside.contains(&edge.from) == member && inside.contains(&edge.to) == member
            })
            .cloned()
            .collect();
        sugiyama_layout(&part, config).positions
    };
    let mut outer = component(false);
    let mut inner = component(true);
    let top = inner.values().map(|p| p.1).min()?;
    let left = inner.values().map(|p| p.0).min()?;
    let mut extra_left = 0;
    if let Some(edge) = bridge {
        let &(sx, sy) = outer.get(&edge.from)?;
        let &(tx, ty) = inner.get(&edge.to)?;
        let bottom = sy + node_box_height(graph, &edge.from);
        if ty != top
            || outer
                .iter()
                .any(|(id, p)| p.1 + node_box_height(graph, id) > bottom)
        {
            return None;
        }
        let source = sx + node_box_width(graph, &edge.from) / 2;
        let target = tx - left + SG_BORDER_PAD + node_box_width(graph, &edge.to) / 2;
        // Keep the vertical crossing beyond the title plus a border cell.
        // Only expand the left edge; do not separate siblings inside the group.
        extra_left = (group.label.width() + 3).saturating_sub(target);
        let port = source.max(target + extra_left);
        for p in outer.values_mut() {
            p.0 += port - source;
        }
        // The border occupies one of the gap rows. Leave at least two
        // unobstructed rows before it, even with compact spacing.
        let entry_row = bottom + config.layer_gap.max(3) - 1 + SG_BORDER_PAD;
        for (x, y) in inner.values_mut() {
            *x = *x - left + SG_BORDER_PAD + (port - target);
            *y = *y - top + entry_row;
        }
    } else {
        let right = outer
            .iter()
            .map(|(id, p)| p.0 + node_box_width(graph, id))
            .max()?;
        for (x, y) in inner.values_mut() {
            *x = *x - left + right + config.node_gap.max(1) + SG_BORDER_PAD;
            *y = *y - top + SG_BORDER_PAD;
        }
    }
    outer.extend(inner);
    let mut border = compute_subgraph_bounds(graph, &outer).pop()?;
    border.col = border.col.checked_sub(extra_left)?;
    border.width += extra_left;
    Some((outer, border))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser;

    #[test]
    fn a_clear_entry_needs_no_repacking() {
        let graph = parser::parse("flowchart TD\nA --> B\nsubgraph svc\nB --> C\nend").unwrap();
        let config = LayoutConfig::with_gaps(3, 4);
        let positions = sugiyama_layout(&graph, &config).positions;
        let bounds = compute_subgraph_bounds(&graph, &positions).pop().unwrap();
        assert!(separate(&graph, &config, &positions, &bounds).is_none());
    }
}
