//! The same source must always produce the same diagram.
//!
//! `HashMap`/`HashSet` iteration order changes from one map to the next, so
//! any layout decision that leaks it shows up as output that differs between
//! renders of one input, within a single process.

use std::collections::BTreeMap;

use mermaid_text::layout::LayoutBackend;
use mermaid_text::{RenderOptions, render_with_options};

/// Two long edges out of `N0n`: the native layout gives each a stand-in node
/// in the middle layer, and the order those are bucketed in decided whether
/// `N1n` or `N5n` came out on top.
const TWO_LONG_EDGES: &str = "flowchart LR
N2n --> N1n
N2n --> N5n
N0n --> N2n
N0n --> N5n
N0n --> N1n
";

/// Shrunk from a random graph: two long edges (`N2 ==> N0`, `N2 --> N6`) pass
/// the layer that holds a subgraph, so the native layout has two stand-in
/// nodes to order next to it.
const LONG_EDGES_PAST_A_SUBGRAPH: &str = "flowchart TD
subgraph S
N5
end
N1 --- N5
N2 ==> N0
N5 --> N0
N5 ==> N6
N2 --> N6
";

/// Shrunk from a random graph: a subgraph block and a free node tie for
/// position in one layer of the default backend.
const SUBGRAPH_BLOCK_TIED_WITH_A_NODE: &str = "flowchart RL
N0n(N0n)
subgraph S
N4n
end
N0n --> N4n
N4n --> N5n
N2n --> N6n
N5n --> N0n
N1n --> N4n
";

/// A left-to-right subgraph inside a top-down chart, with four members that no
/// edge orders among themselves: the native layout sorts such members
/// topologically, and its starting queue came out of a hash map.
const UNORDERED_MEMBERS_OF_A_SIDEWAYS_SUBGRAPH: &str = "flowchart TD
subgraph S
direction LR
A --> E
B --> E
C --> E
D --> E
end
X --> A
X --> B
X --> C
X --> D
";

/// Every render builds its maps afresh and Rust seeds each map differently,
/// so repeated renders in one process see different iteration orders. Before
/// the fixes these inputs split no more evenly than about 43/57 between two
/// outputs (or across 24), so 60 identical renders by luck is out of reach.
const RUNS: usize = 60;

fn distinct_renders(source: &str, backend: LayoutBackend) -> BTreeMap<String, usize> {
    let options = RenderOptions {
        backend,
        ..RenderOptions::default()
    };
    let mut seen = BTreeMap::new();
    for _ in 0..RUNS {
        let out = render_with_options(source, &options).expect("source renders");
        *seen.entry(out).or_insert(0) += 1;
    }
    seen
}

fn assert_deterministic(source: &str, backend: LayoutBackend) {
    let seen = distinct_renders(source, backend);
    let report: Vec<String> = seen
        .iter()
        .map(|(out, n)| format!("--- {n} of {RUNS} renders ---\n{out}"))
        .collect();
    assert_eq!(
        seen.len(),
        1,
        "one input rendered {} different ways:\n{}",
        seen.len(),
        report.join("\n")
    );
}

/// Row of the line that draws `label` inside a box, and its column there.
fn position_of(output: &str, label: &str) -> (usize, usize) {
    let needle = format!(" {label} ");
    let mut found = output.lines().enumerate().filter_map(|(row, line)| {
        line.find(&needle)
            .map(|byte| (row, line[..byte].chars().count()))
    });
    let first = found
        .next()
        .unwrap_or_else(|| panic!("no box labelled {label} in:\n{output}"));
    assert!(
        found.next().is_none(),
        "{label} is drawn twice in:\n{output}"
    );
    first
}

fn render_native(source: &str) -> String {
    let options = RenderOptions {
        backend: LayoutBackend::Native,
        ..RenderOptions::default()
    };
    render_with_options(source, &options).expect("source renders")
}

#[test]
fn native_layout_orders_long_edges_the_same_every_time() {
    assert_deterministic(TWO_LONG_EDGES, LayoutBackend::Native);
}

/// "The same every time" would also hold for any fixed order. The order is
/// the one the edges are declared in: `N0n --> N5n` comes before
/// `N0n --> N1n`, so `N5n` is the upper target.
#[test]
fn native_layout_places_long_edge_targets_in_declaration_order() {
    let out = render_native(TWO_LONG_EDGES);
    let (n5_row, n5_col) = position_of(&out, "N5n");
    let (n1_row, n1_col) = position_of(&out, "N1n");
    assert_eq!(n5_col, n1_col, "both targets share the last layer:\n{out}");
    assert!(n5_row < n1_row, "N5n must sit above N1n:\n{out}");
}

#[test]
fn native_layout_orders_long_edges_past_a_subgraph_the_same_every_time() {
    assert_deterministic(LONG_EDGES_PAST_A_SUBGRAPH, LayoutBackend::Native);
}

#[test]
fn native_layout_orders_sideways_subgraph_members_the_same_every_time() {
    assert_deterministic(
        UNORDERED_MEMBERS_OF_A_SIDEWAYS_SUBGRAPH,
        LayoutBackend::Native,
    );
}

/// Members that no edge orders keep the order they were declared in, and the
/// one they all point to comes last.
#[test]
fn native_layout_keeps_unordered_subgraph_members_in_declaration_order() {
    let out = render_native(UNORDERED_MEMBERS_OF_A_SIDEWAYS_SUBGRAPH);
    let placed: Vec<(usize, usize)> = ["A", "B", "C", "D", "E"]
        .iter()
        .map(|label| position_of(&out, label))
        .collect();
    assert!(
        placed.iter().all(|&(row, _)| row == placed[0].0),
        "the members share one row:\n{out}"
    );
    assert!(
        placed.windows(2).all(|pair| pair[0].1 < pair[1].1),
        "members must read A B C D E from the left:\n{out}"
    );
}

/// A small generator with a fixed seed, so the inputs are the same on every
/// run and on every machine.
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, bound: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) % bound
    }
}

fn random_flowchart(rng: &mut Lcg) -> String {
    let direction = ["TD", "LR", "RL", "BT"][rng.below(4) as usize];
    let nodes = 4 + rng.below(4);
    let mut source = format!("flowchart {direction}\n");
    if rng.below(2) == 0 {
        let inner = ["LR", "TB"][rng.below(2) as usize];
        let members = 1 + rng.below(nodes - 1);
        source.push_str("subgraph S\n");
        if rng.below(2) == 0 {
            source.push_str(&format!("direction {inner}\n"));
        }
        for member in 0..members {
            source.push_str(&format!("N{member}\n"));
        }
        source.push_str("end\n");
    }
    for _ in 0..nodes + rng.below(3) {
        let (from, to) = (rng.below(nodes), rng.below(nodes));
        if from != to {
            source.push_str(&format!("N{from} --> N{to}\n"));
        }
    }
    source
}

/// A net for hash-order leaks nobody has found yet. Before the two fixes,
/// about one input in nine from a generator like this rendered more than one
/// way on the native layout.
#[test]
fn native_layout_is_deterministic_on_random_flowcharts() {
    const GRAPHS: usize = 200;
    const RENDERS: usize = 6;
    let mut rng = Lcg(0x70_82_92);
    let mut varying = Vec::new();
    for _ in 0..GRAPHS {
        let source = random_flowchart(&mut rng);
        let first = render_native(&source);
        if (1..RENDERS).any(|_| render_native(&source) != first) {
            varying.push(source);
        }
    }
    assert!(
        varying.is_empty(),
        "{} of {GRAPHS} inputs rendered more than one way; the first:\n{}",
        varying.len(),
        varying[0]
    );
}

/// Random flowcharts with one or two subgraphs, some of them nested: the
/// shapes `ascii-dag` 0.9.1 varied on.
fn random_subgraph_flowchart(rng: &mut Lcg) -> String {
    let direction = ["TD", "LR", "RL", "BT"][rng.below(4) as usize];
    let nodes = 4 + rng.below(4);
    let mut source = format!("flowchart {direction}\n");
    let split = 1 + rng.below(nodes - 2);
    let nested = rng.below(3) == 0;
    source.push_str("subgraph S\n");
    for member in 0..split {
        source.push_str(&format!("N{member}\n"));
    }
    if !nested {
        source.push_str("end\n");
    }
    if rng.below(2) == 0 {
        source.push_str(&format!("subgraph T\nN{split}\nend\n"));
    }
    if nested {
        source.push_str("end\n");
    }
    for _ in 0..nodes + rng.below(3) {
        let (from, to) = (rng.below(nodes), rng.below(nodes));
        if from != to {
            source.push_str(&format!("N{from} --> N{to}\n"));
        }
    }
    source
}

/// On `ascii-dag` 0.9.1 about one input in ten from this shape varied.
#[test]
fn default_layout_is_deterministic_on_random_subgraph_flowcharts() {
    const GRAPHS: usize = 200;
    const RENDERS: usize = 8;
    let mut rng = Lcg(0x11_00_01);
    let mut varying = Vec::new();
    for _ in 0..GRAPHS {
        let source = random_subgraph_flowchart(&mut rng);
        let render = || render_with_options(&source, &RenderOptions::default());
        let first = render().expect("source renders");
        if (1..RENDERS).any(|_| render().expect("source renders") != first) {
            varying.push(source);
        }
    }
    assert!(
        varying.is_empty(),
        "{} of {GRAPHS} inputs rendered more than one way; the first:\n{}",
        varying.len(),
        varying[0]
    );
}

// The default backend already ordered the next two cases before this file
// existed. They are here so a dependency upgrade or a change to the Sugiyama
// post-passes cannot introduce the same leak unnoticed.

#[test]
fn default_layout_orders_sideways_subgraph_members_the_same_every_time() {
    assert_deterministic(
        UNORDERED_MEMBERS_OF_A_SIDEWAYS_SUBGRAPH,
        LayoutBackend::Sugiyama,
    );
}

#[test]
fn default_layout_orders_long_edges_the_same_every_time() {
    assert_deterministic(TWO_LONG_EDGES, LayoutBackend::Sugiyama);
}

/// `ascii-dag` before 0.10.1 ordered tied subgraph blocks by hash-map
/// iteration order.
#[test]
fn default_layout_is_deterministic_around_a_subgraph() {
    assert_deterministic(SUBGRAPH_BLOCK_TIED_WITH_A_NODE, LayoutBackend::Sugiyama);
}
