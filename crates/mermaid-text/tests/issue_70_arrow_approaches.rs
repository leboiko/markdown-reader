use mermaid_text::{RenderOptions, render, render_ascii, render_with_options};

fn assert_horizontal_approaches(source: &str, left: bool, expected: usize, ascii: bool) {
    let output = if ascii {
        render_ascii(source)
    } else {
        render(source)
    }
    .unwrap();
    let tip = match (ascii, left) {
        (true, false) => '>',
        (true, true) => '<',
        (false, false) => '▸',
        (false, true) => '◂',
    };
    let stroke = if ascii { '-' } else { '─' };
    let mut count = 0;
    for row in output.lines() {
        let cells: Vec<_> = row.chars().collect();
        for (col, ch) in cells.iter().enumerate() {
            if *ch == tip {
                count += 1;
                let tail = if left { col + 1 } else { col.wrapping_sub(1) };
                assert_eq!(
                    cells.get(tail),
                    Some(&stroke),
                    "arrow needs horizontal approach at column {col}:\n{output}"
                );
            }
        }
    }
    assert_eq!(
        count, expected,
        "all destinations must retain arrows:\n{output}"
    );
}

fn fan_out(direction: &str, ascii: bool) {
    assert_horizontal_approaches(
        &format!("flowchart {direction}\nA --> B\nA --> C\nA --> D"),
        direction == "RL",
        3,
        ascii,
    );
}

fn fan_in(direction: &str, ascii: bool) {
    assert_horizontal_approaches(
        &format!("flowchart {direction}\nA --> D\nB --> D\nC --> D"),
        direction == "RL",
        3,
        ascii,
    );
}

fn labelled_decision(direction: &str, ascii: bool) {
    let source = format!(
        "flowchart {direction}\nA[Start] --> B{{Ready?}}\nB -- yes --> C[Ship]\nB -- no --> D[Fix]\nD --> B"
    );
    assert_horizontal_approaches(&source, direction == "RL", 3, ascii);
    let output = render(&source).unwrap();
    assert!(output.contains("yes") && output.contains("no"));
    assert_eq!(
        output.matches('▴').count(),
        1,
        "back edge must retain its own attachment direction: {output}"
    );
}

#[test]
fn lr_fan_out_unicode() {
    fan_out("LR", false);
}
#[test]
fn lr_fan_out_ascii() {
    fan_out("LR", true);
}
#[test]
fn rl_fan_out_unicode() {
    fan_out("RL", false);
}
#[test]
fn rl_fan_out_ascii() {
    fan_out("RL", true);
}
#[test]
fn lr_fan_in_unicode() {
    fan_in("LR", false);
}
#[test]
fn lr_fan_in_ascii() {
    fan_in("LR", true);
}
#[test]
fn rl_fan_in_unicode() {
    fan_in("RL", false);
}
#[test]
fn rl_fan_in_ascii() {
    fan_in("RL", true);
}
#[test]
fn lr_labelled_decision_unicode() {
    labelled_decision("LR", false);
}
#[test]
fn lr_labelled_decision_ascii() {
    labelled_decision("LR", true);
}
#[test]
fn rl_labelled_decision_unicode() {
    labelled_decision("RL", false);
}
#[test]
fn rl_labelled_decision_ascii() {
    labelled_decision("RL", true);
}

/// One node of an unrelated shape must not disable the preference for the
/// whole graph, whichever end of the edge it sits on.
///
/// Two targets keep the lanes clear: a taller node in a wider fan-out can shift
/// its siblings off-row, where the crowded-lane rule takes over. Targets are
/// checked in LR only: in RL any wider target, rectangles included, eats into
/// the layer gap and leaves no room to turn.
#[test]
fn every_node_shape_keeps_horizontal_approaches() {
    let shapes = [
        "(N)", "([N])", "[[N]]", "[(N)]", "((N))", "(((N)))", "{N}", "{{N}}", ">N]", "[/N/]",
        "[\\N\\]", "[/N\\]", "[\\N/]",
    ];
    for direction in ["LR", "RL"] {
        for shape in shapes {
            let left = direction == "RL";
            let as_source = format!("flowchart {direction}\nA{shape} --> B\nA --> C");
            assert_horizontal_approaches(&as_source, left, 2, false);
            if !left {
                let as_target = format!("flowchart LR\nA --> B{shape}\nA --> C");
                assert_horizontal_approaches(&as_target, left, 2, false);
            }
        }
    }
}

/// The label of one edge must not be painted over another edge's arrowhead.
/// Whether it lands there depends on the label width, so sweep it.
#[test]
fn labels_never_erase_arrowheads() {
    for (direction, tip) in [("LR", '▸'), ("RL", '◂')] {
        for width in 1..=14 {
            let label = "x".repeat(width);
            let source = format!(
                "flowchart {direction}\nBuild --> Test\nBuild -->|hotfix| Ship\nTest -->|{label}| Ship"
            );
            let output = render(&source).unwrap();
            assert_eq!(
                output.matches(tip).count(),
                3,
                "width {width} label hides an arrowhead:\n{output}"
            );
            assert!(output.contains(&label), "label dropped:\n{output}");
            assert!(output.contains("hotfix"), "label dropped:\n{output}");
        }
    }
}

/// Two columns between the attach points leave no room for a separate turn.
/// Forcing one would run the line along the source box's wall, so it looks
/// detached; each source must keep its horizontal exit instead.
#[test]
fn narrow_gap_keeps_horizontal_exit_from_source() {
    let options = RenderOptions {
        gaps_override: Some((4, 1)),
        ..Default::default()
    };
    let output = render_with_options("flowchart LR\nA --> D\nB --> D\nC --> D", &options).unwrap();
    for exit in ["│ A │──┐", "│ B │──▸│ D │", "│ C │──┘"] {
        assert!(output.contains(exit), "missing {exit:?}:\n{output}");
    }
}

/// Later lines of a multi-line label need the same protection as the first:
/// they must not hide arrowheads, run into another label or cut into a box.
#[test]
fn every_line_of_a_label_stays_clear() {
    let sources = [
        (
            "Build --> Test\nBuild -->|hotfix| Ship\nTest -->|{}| Ship",
            3,
        ),
        ("Build -->|{}| Test\nBuild --> Ship\nBuild --> Docs", 3),
    ];
    for (body, arrows) in sources {
        for width in 2..=12 {
            for lines in 2..=3 {
                let parts: Vec<_> = ["q", "z", "y"][..lines]
                    .iter()
                    .map(|c| c.repeat(width))
                    .collect();
                let source = format!("flowchart LR\n{body}").replace("{}", &parts.join("<br/>"));
                let output = render(&source).unwrap();
                assert_eq!(output.matches('▸').count(), arrows, "{source}\n{output}");
                // Splitting on non-letters also catches labels glued together.
                let words: Vec<_> = output.split(|c: char| !c.is_alphabetic()).collect();
                let names = ["Build", "Test", "Ship", "Docs", "hotfix"];
                let expected = parts
                    .iter()
                    .map(String::as_str)
                    .chain(names.into_iter().filter(|name| body.contains(name)));
                for word in expected {
                    assert!(
                        words.contains(&word),
                        "{word:?} damaged:\n{source}\n{output}"
                    );
                }
                // Each box keeps its complete top and bottom border.
                let boxes: Vec<_> = names[..4].iter().filter(|n| body.contains(**n)).collect();
                for name in &boxes {
                    let same_size = boxes.iter().filter(|n| n.len() == name.len()).count();
                    let edge = "─".repeat(name.len() + 2);
                    for border in [format!("┌{edge}┐"), format!("└{edge}┘")] {
                        assert!(
                            output.matches(&border).count() >= same_size,
                            "{name} box damaged:\n{source}\n{output}"
                        );
                    }
                }
            }
        }
    }
}
