//! Issue #70: horizontal arrow approaches must not buy their tails with extra
//! crossings. The router-level comparison against unguarded passes lives in
//! `src/layout/router.rs`; these tests pin what a reader sees.

use mermaid_text::render;

#[test]
fn preference_that_would_cross_edges_is_dropped() {
    let output =
        render("flowchart LR\nN4 --> N1\nN1 --> N4\nN1 --> N3\nN0 --> N3").expect("renders");
    assert!(!output.contains('┼'), "unexpected crossing:\n{output}");
    let tips = output.chars().filter(|c| "▸◂▴▾".contains(*c)).count();
    assert_eq!(tips, 4, "every edge keeps its arrowhead:\n{output}");
}

#[test]
fn tails_survive_when_the_crossing_is_there_either_way() {
    let source = "flowchart LR\nN0 --> N1\nN2 --> N0\nN2 --> N4\nN4 --> N0\nN1 --> N2";
    let output = render(source).expect("renders");
    assert_eq!(output.matches('▸').count(), 3, "{output}");
    assert_eq!(output.matches("─▸").count(), 3, "lost a tail:\n{output}");
}
