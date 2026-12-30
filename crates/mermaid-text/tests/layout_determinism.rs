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

/// Minimal input found by shrinking a random graph: a subgraph block and a
/// free node tie for position in one layer of the default backend.
const LONG_EDGES_AROUND_SUBGRAPH: &str = "flowchart RL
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

#[test]
fn native_layout_orders_long_edges_the_same_every_time() {
    assert_deterministic(TWO_LONG_EDGES, LayoutBackend::Native);
}

#[test]
fn native_layout_is_deterministic_around_a_subgraph() {
    assert_deterministic(LONG_EDGES_AROUND_SUBGRAPH, LayoutBackend::Native);
}

#[test]
fn native_layout_orders_sideways_subgraph_members_the_same_every_time() {
    assert_deterministic(
        UNORDERED_MEMBERS_OF_A_SIDEWAYS_SUBGRAPH,
        LayoutBackend::Native,
    );
}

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

/// Fails on `ascii-dag` 0.9.1, which orders tied subgraph blocks by hash-map
/// iteration order. Fixed upstream in 0.10.1; see
/// `docs/issues/layout-determinism.md` for why the upgrade is separate work.
#[test]
#[ignore = "needs ascii-dag >= 0.10.1 (docs/issues/layout-determinism.md)"]
fn default_layout_is_deterministic_around_a_subgraph() {
    assert_deterministic(LONG_EDGES_AROUND_SUBGRAPH, LayoutBackend::Sugiyama);
}
