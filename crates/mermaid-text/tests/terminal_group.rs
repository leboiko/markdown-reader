//! Terminal subgraphs with a second root must not enclose external nodes.
use mermaid_text::{RenderOptions, render_with_options};
use unicode_width::UnicodeWidthStr;

fn compact(source: &str) -> String {
    render_with_options(
        source,
        &RenderOptions {
            gaps_override: Some((3, 4)),
            ..Default::default()
        },
    )
    .unwrap()
}

#[test]
fn bridge_clears_external_labels_and_the_group_title() {
    let diagram = compact(
        "flowchart TD
  U[用户] --> C[Gateway CLI]
  M[服务] --> C
  C -->|独立运行| N[启动 Worker]
  C -->|连接已有实例| I[本地 IPC]
  subgraph running[已经运行的 Gateway]
    T[TUI] --> A[worker-engine]
    S[IPC Server] --> A
  end
  I --> S",
    );
    let (above, below) = diagram.split_once('╭').unwrap();
    for label in [
        "用户",
        "服务",
        "Gateway CLI",
        "独立运行",
        "启动 Worker",
        "连接已有实例",
        "本地 IPC",
    ] {
        assert!(above.contains(label), "{diagram}");
    }
    assert!(below.starts_with("─已经运行的 Gateway─"), "{diagram}");
    assert!(
        below
            .lines()
            .any(|line| line.contains("TUI") && line.contains("IPC Server")),
        "{diagram}"
    );
    let crossing = above
        .lines()
        .rev()
        .nth(1)
        .unwrap()
        .split_once('│')
        .unwrap()
        .0
        .width();
    let title_end = above.lines().last().unwrap().width() + "╭─已经运行的 Gateway".width();
    assert!(crossing > title_end, "{diagram}");
}

#[test]
fn detached_group_does_not_merge_same_label_nodes() {
    let diagram = compact(
        "flowchart TD
  TUI[Gateway TUI] --> A[Queue]
  CLI[Gateway CLI] --> A[Queue]
  subgraph worker-engine
    Queue --> Broker
    Queue --> TaskStore
    Broker --> Run
    Broker --> BrokerJobs
    BrokerJobs --> Job
  end",
    );
    assert_eq!(diagram.matches("│ Queue │").count(), 2, "{diagram}");
    assert!(
        diagram
            .lines()
            .any(|line| line.contains("│ Gateway TUI │") && line.contains("│ Gateway CLI │")),
        "{diagram}"
    );
}
