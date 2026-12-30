use super::*;
use crate::layout::layered::LayoutConfig;
use crate::layout::sugiyama::sugiyama_layout;
use crate::parser::flowchart::parse;

type Positions = HashMap<String, (usize, usize)>;

fn at(entries: &[(&str, usize, usize)]) -> Positions {
    entries
        .iter()
        .map(|&(id, col, row)| (id.to_owned(), (col, row)))
        .collect()
}

fn laid_out(source: &str) -> (Graph, Positions) {
    let graph = parse(source).expect("source parses");
    let positions = sugiyama_layout(&graph, &LayoutConfig::default()).positions;
    (graph, positions)
}

/// Where each level starts, for 5x3 nodes given as `(id, level, cross)`.
fn offsets(source: &str, nodes: &[(&str, usize, usize)], dummies: &[usize]) -> Vec<usize> {
    let graph = parse(source).expect("source parses");
    let nodes: HashMap<&str, Placed> = nodes
        .iter()
        .map(|&(id, level, cross)| {
            let node = Placed {
                level,
                cross,
                cross_size: 5,
                flow_size: 3,
            };
            (id, node)
        })
        .collect();
    let edges: Vec<&Edge> = graph.edges.iter().collect();
    level_offsets(&graph, &nodes, &edges, dummies)
}

#[test]
fn one_labelled_edge_widens_every_level() {
    let nodes = [("A", 0, 0), ("B", 1, 0), ("C", 2, 0)];
    let plain = offsets("graph TD\nA-->B\nB-->C", &nodes, &[0, 0, 0]);
    assert_eq!(plain, [0, 5, 10]);
    let labelled = offsets("graph TD\nA-->|x|B\nB-->C", &nodes, &[0, 0, 0]);
    assert_eq!(labelled, [0, 7, 14], "the unlabelled level widens too");
}

#[test]
fn sources_that_would_overlap_get_a_row_each() {
    // A and B both turn towards the far side, over each other.
    let crossing = [("A", 0, 0), ("B", 0, 10), ("C", 1, 20), ("D", 1, 30)];
    let out = offsets("graph TD\nA-->D\nB-->C", &crossing, &[0, 0]);
    assert_eq!(out, [0, 6]);
    // Side by side they share one row.
    let apart = [("A", 0, 0), ("B", 0, 20), ("C", 1, 8), ("D", 1, 28)];
    let out = offsets("graph TD\nA-->C\nB-->D", &apart, &[0, 0]);
    assert_eq!(out, [0, 5]);
}

#[test]
fn one_source_with_several_targets_takes_one_row() {
    let nodes = [("A", 0, 10), ("B", 1, 0), ("C", 1, 20)];
    let out = offsets("graph TD\nA-->B\nA-->C", &nodes, &[0, 0]);
    assert_eq!(out, [0, 5]);
}

#[test]
fn routing_rows_stop_at_the_cap() {
    let ids: Vec<String> = (0..12).map(|i| format!("S{i}")).collect();
    let mut source = String::from("graph TD\n");
    let mut nodes: Vec<(&str, usize, usize)> = vec![("T", 1, 500)];
    for (i, id) in ids.iter().enumerate() {
        source.push_str(&format!("{id}-->T\n"));
        nodes.push((id, 0, i * 10));
    }
    let out = offsets(&source, &nodes, &[0, 0]);
    // 3 rows of box, 2 of gap and 7 beyond the first of 8 routing rows.
    assert_eq!(out, [0, 12], "12 sources share 8 rows");
}

#[test]
fn long_edges_passing_a_level_reserve_rows_there() {
    let nodes = [("A", 0, 0), ("B", 1, 0), ("C", 2, 0)];
    let out = offsets("graph TD\nA-->B\nB-->C", &nodes, &[0, 3, 0]);
    assert_eq!(out, [0, 5, 12]);
}

#[test]
fn nested_borders_stack_where_they_open_and_close() {
    let source = "graph TD\nsubgraph O\nsubgraph I\nA\nend\nB\nend\nA-->B\nB-->C";
    let nodes = [("A", 0, 0), ("B", 1, 0), ("C", 2, 0)];
    // Two borders open above A, I closes under A, O closes under B.
    assert_eq!(offsets(source, &nodes, &[0, 0, 0]), [6, 13, 20]);
}

#[test]
fn a_single_level_reserves_no_border_rows() {
    let out = offsets("graph TD\nsubgraph S\nA\nB\nend", &[("A", 0, 0)], &[0]);
    assert_eq!(out, [0]);
}

/// Positions `ascii-dag` 0.9.1 produced for the same source.
#[test]
fn a_diagram_without_subgraphs_is_placed_as_before() {
    let (_, out) = laid_out("graph LR\nA-->|go|B\nA-->C\nB-->D\nC-->D\nA-->D\nE-->D\nA-->E");
    let expected = [
        ("A", 0, 15),
        ("B", 12, 6),
        ("C", 12, 12),
        ("D", 25, 15),
        ("E", 12, 18),
    ];
    assert_eq!(out, at(&expected));
}

#[test]
fn a_chain_leaving_a_subgraph_stays_straight_in_every_direction() {
    for direction in ["LR", "RL", "TD", "BT"] {
        let source = format!("graph {direction}\nsubgraph S\nA-->B\nend\nB-->C\nC-->D\nD-->E");
        let (graph, out) = laid_out(&source);
        let horizontal = graph.direction.is_horizontal();
        let cross: Vec<usize> = ["A", "B", "C", "D", "E"]
            .iter()
            .map(|id| if horizontal { out[*id].1 } else { out[*id].0 })
            .collect();
        assert!(
            cross.iter().all(|&c| c == cross[0]),
            "{direction}: {cross:?}"
        );
        assert!(cross[0] > 0, "{direction}: the cluster did not move to 0");
    }
}

const FAN_IN: &str = "graph LR\nsubgraph S\nA\nB\nend\nL-->A\nL-->B\nI\nX-->Y";

/// A and B are members; L, I, X and Y are outside, each in a layer of its own.
fn fan_in_positions() -> Positions {
    at(&[
        ("L", 0, 0),
        ("A", 20, 10),
        ("B", 20, 20),
        ("I", 40, 0),
        ("X", 60, 0),
        ("Y", 80, 0),
    ])
}

#[test]
fn a_node_with_several_neighbours_takes_their_median_and_no_more_moves() {
    let graph = parse(FAN_IN).expect("source parses");
    let mut positions = fan_in_positions();
    align_loose_nodes(&mut positions, &graph);
    let mut expected = fan_in_positions();
    expected.insert("L".to_owned(), (0, 15));
    assert_eq!(positions, expected, "I, X and Y have no anchor");
    align_loose_nodes(&mut positions, &graph);
    assert_eq!(positions, expected, "a second pass changes nothing");
}

#[test]
fn a_loose_chain_is_anchored_outwards_from_the_subgraph() {
    let graph = parse("graph LR\nsubgraph S\nA\nend\nE-->D\nD-->C\nC-->A").expect("parses");
    let mut positions = at(&[("E", 0, 0), ("D", 20, 0), ("C", 40, 0), ("A", 60, 8)]);
    align_loose_nodes(&mut positions, &graph);
    assert!(positions.values().all(|p| p.1 == 8), "{positions:?}");
}

#[test]
fn layers_with_several_nodes_are_left_alone() {
    let graph = parse("graph LR\nsubgraph S\nA\nend\nA-->B\nA-->C").expect("parses");
    let mut positions = at(&[("A", 0, 20), ("B", 20, 0), ("C", 20, 4)]);
    let before = positions.clone();
    align_loose_nodes(&mut positions, &graph);
    assert_eq!(positions, before);
}

#[test]
fn a_node_reaching_into_a_subgraphs_levels_is_left_alone() {
    let graph = parse("graph LR\nsubgraph S\nA\nB\nend\nA-->W").expect("parses");
    // W starts before the block does, but its box runs into it.
    let mut positions = at(&[("A", 4, 10), ("B", 30, 10), ("W", 2, 0)]);
    let before = positions.clone();
    align_loose_nodes(&mut positions, &graph);
    assert_eq!(positions, before);
}

#[test]
fn diagrams_without_subgraphs_are_not_realigned() {
    let graph = parse("graph LR\nA-->B\nB-->C").expect("parses");
    let mut positions = at(&[("A", 0, 9), ("B", 20, 0), ("C", 40, 0)]);
    let before = positions.clone();
    align_loose_nodes(&mut positions, &graph);
    assert_eq!(positions, before);
}

const STACKED: &str = "graph TD\nsubgraph U\nA\nB\nend\nsubgraph L\nC-->D\nend\nA-->C\nB-->C";

#[test]
fn a_subgraph_only_entered_moves_under_its_sources_in_one_piece() {
    let graph = parse(STACKED).expect("parses");
    let mut positions = at(&[("A", 20, 0), ("B", 40, 0), ("C", 2, 10), ("D", 4, 20)]);
    align_entered_subgraphs(&mut positions, &graph);
    let expected = at(&[("A", 20, 0), ("B", 40, 0), ("C", 30, 10), ("D", 32, 20)]);
    assert_eq!(positions, expected);
    align_entered_subgraphs(&mut positions, &graph);
    assert_eq!(positions, expected, "a second pass changes nothing");
}

#[test]
fn a_sideways_diagram_moves_the_block_along_rows() {
    let graph = parse(&STACKED.replace("TD", "LR")).expect("parses");
    let mut positions = at(&[("A", 0, 10), ("B", 0, 20), ("C", 20, 0), ("D", 40, 2)]);
    align_entered_subgraphs(&mut positions, &graph);
    let expected = at(&[("A", 0, 10), ("B", 0, 20), ("C", 20, 15), ("D", 40, 17)]);
    assert_eq!(positions, expected);
}

/// The block keeps its shape when the move would push part of it off canvas.
#[test]
fn a_block_stops_at_the_canvas_edge_as_one_piece() {
    let graph = parse(STACKED).expect("parses");
    let mut positions = at(&[("A", 0, 0), ("B", 2, 0), ("C", 30, 10), ("D", 10, 20)]);
    align_entered_subgraphs(&mut positions, &graph);
    assert_eq!((positions["C"].0, positions["D"].0), (20, 0));
}

fn assert_block_stays(source: &str, positions: &[(&str, usize, usize)]) {
    let graph = parse(source).expect("parses");
    let mut moved = at(positions);
    align_entered_subgraphs(&mut moved, &graph);
    assert_eq!(moved, at(positions));
}

const APART: [(&str, usize, usize); 4] = [("A", 20, 0), ("B", 40, 0), ("C", 2, 10), ("D", 4, 20)];

#[test]
fn a_block_with_an_edge_leaving_it_stays() {
    let source = format!("{STACKED}\nD-->E");
    assert_block_stays(&source, &[&APART[..], &[("E", 4, 30)]].concat());
}

#[test]
fn a_block_with_a_node_beside_it_stays() {
    let source = format!("{STACKED}\nE");
    // E starts above the block, but its box reaches down into it.
    assert_block_stays(&source, &[&APART[..], &[("E", 60, 8)]].concat());
}

#[test]
fn a_block_already_under_its_sources_is_not_nudged() {
    let nodes = [("A", 20, 0), ("B", 22, 0), ("C", 19, 10), ("D", 4, 20)];
    assert_block_stays(STACKED, &nodes);
}

/// A small generator with a fixed seed.
fn below(state: &mut u64, bound: u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*state >> 33) % bound
}

/// A flowchart with one or two subgraphs, some of them nested.
fn random_clustered(state: &mut u64) -> String {
    let direction = ["TD", "LR", "RL", "BT"][below(state, 4) as usize];
    let nodes = 4 + below(state, 5);
    let split = 1 + below(state, nodes - 2);
    let mut source = format!("graph {direction}\nsubgraph S\n");
    for member in 0..split {
        source.push_str(&format!("N{member}\n"));
    }
    let nested = below(state, 3) == 0;
    if !nested {
        source.push_str("end\n");
    }
    if below(state, 2) == 0 {
        source.push_str(&format!("subgraph T\nN{split}\nend\n"));
    }
    if nested {
        source.push_str("end\n");
    }
    for _ in 0..nodes + below(state, 3) {
        let (from, to) = (below(state, nodes), below(state, nodes));
        if from != to {
            source.push_str(&format!("N{from}-->N{to}\n"));
        }
    }
    source
}

/// `ascii-dag` 0.9.1 put one node on top of another in a few percent of such
/// graphs.
#[test]
fn no_node_lands_on_another() {
    let mut state = 0x0DA6_u64;
    for _ in 0..600 {
        let source = random_clustered(&mut state);
        let (graph, positions) = laid_out(&source);
        let ids: Vec<&str> = graph.nodes.iter().map(|n| n.id.as_str()).collect();
        for (i, a) in ids.iter().enumerate() {
            for b in &ids[i + 1..] {
                let hit = [false, true].iter().all(|&across| {
                    let a = extent(&positions, &graph, a, across);
                    let b = extent(&positions, &graph, b, across);
                    matches!((a, b), (Some(a), Some(b)) if a.0 < b.1 && b.0 < a.1)
                });
                assert!(!hit, "{a} and {b} overlap in:\n{source}");
            }
        }
    }
}

#[test]
fn a_straight_edge_takes_no_routing_row() {
    // C-->D drops straight through the span A-->B turns across.
    let nodes = [("A", 0, 0), ("B", 1, 20), ("C", 0, 10), ("D", 1, 10)];
    let out = offsets("graph TD\nA-->B\nC-->D", &nodes, &[0, 0]);
    assert_eq!(out, [0, 5]);
}

#[test]
fn a_block_entered_from_above_is_laid_out_under_its_sources() {
    let (graph, out) = laid_out(
        "graph TD\nsubgraph F\nUI[Browser UI]\nSW[Service Worker]\nend\n\
         subgraph B\nAPI[REST API]-->DB\nend\nUI-->API\nSW-->API",
    );
    let sources = median_center(&out, &graph, ["UI", "SW"], false).expect("placed");
    let api = extent(&out, &graph, "API", true).expect("placed");
    assert!(
        (api.0 as f64..api.1 as f64).contains(&sources),
        "API spans {api:?}, its sources' middle is {sources}"
    );
}

/// Running the two passes on a finished layout must not keep moving things:
/// no second shift, and no creeping away from the leading edge.
#[test]
fn the_alignment_passes_settle_without_drifting() {
    let mut state = 0x5E77_u64;
    for _ in 0..600 {
        let source = random_clustered(&mut state);
        let (graph, mut positions) = laid_out(&source);
        let pass = |positions: &mut Positions| {
            align_loose_nodes(positions, &graph);
            align_entered_subgraphs(positions, &graph);
        };
        let across = usize::from(graph.direction.is_horizontal());
        let lowest = |p: &Positions| p.values().map(|&(c, r)| [c, r][across]).min();
        pass(&mut positions);
        let once = positions.clone();
        pass(&mut positions);
        assert_eq!(positions, once, "a second pass moved nodes in:\n{source}");
        for _ in 0..6 {
            pass(&mut positions);
        }
        assert_eq!(lowest(&positions), lowest(&once), "drift in:\n{source}");
    }
}
