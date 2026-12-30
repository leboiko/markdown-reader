//! The same source must always produce the same diagram.
//!
//! `HashMap`/`HashSet` iteration order changes from one map to the next, so
//! any layout decision that leaks it shows up as output that differs between
//! renders of one input, within a single process.

use std::collections::BTreeMap;

/// Minimal input found by shrinking a random graph: one long forward edge and
/// one long back edge around a subgraph.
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

fn distinct_renders(source: &str, runs: usize) -> BTreeMap<String, usize> {
    let mut seen = BTreeMap::new();
    for _ in 0..runs {
        let out = mermaid_text::render(source).expect("source renders");
        *seen.entry(out).or_insert(0) += 1;
    }
    seen
}

fn assert_deterministic(source: &str) {
    let seen = distinct_renders(source, 60);
    let report: Vec<String> = seen
        .iter()
        .map(|(out, n)| format!("--- {n} of 60 renders ---\n{out}"))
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
fn long_edges_around_a_subgraph_render_the_same_every_time() {
    assert_deterministic(LONG_EDGES_AROUND_SUBGRAPH);
}
