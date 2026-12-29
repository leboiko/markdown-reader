use mermaid_text::{render, render_ascii};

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
