//! Edge labels must not damage boxes, arrowheads, endpoint markers or their
//! own edge (follow-up to the horizontal arrow approaches of issue #70).

use mermaid_text::{render, render_ascii};

/// Glyphs of one output mode, used to build the expected boxes.
struct Glyphs {
    top: [char; 2],
    bottom: [char; 2],
    h: char,
    v: char,
}

const UNICODE: Glyphs = Glyphs {
    top: ['┌', '┐'],
    bottom: ['└', '┘'],
    h: '─',
    v: '│',
};

const ASCII: Glyphs = Glyphs {
    top: ['+', '+'],
    bottom: ['+', '+'],
    h: '-',
    v: '|',
};

/// Assert that the box of `name` is drawn complete: exact top border, side
/// borders around the name and exact bottom border, all in the same columns.
fn assert_box_intact(output: &str, name: &str, glyphs: &Glyphs) {
    let rows: Vec<Vec<char>> = output.lines().map(|l| l.chars().collect()).collect();
    let border = |[left, right]: [char; 2]| -> Vec<char> {
        let mut out = vec![left];
        out.extend(std::iter::repeat_n(glyphs.h, name.len() + 2));
        out.push(right);
        out
    };
    let middle: Vec<char> = format!("{v} {name} {v}", v = glyphs.v).chars().collect();
    let expected = [border(glyphs.top), middle, border(glyphs.bottom)];
    let width = name.len() + 4;
    let found = rows.windows(3).any(|three| {
        (0..three[1].len()).any(|col| {
            three
                .iter()
                .zip(&expected)
                .all(|(row, want)| row.get(col..col + width) == Some(want.as_slice()))
        })
    });
    assert!(found, "box {name} damaged:\n{output}");
}

/// Assert that every word appears exactly once, not glued to other letters.
fn assert_words_once(output: &str, words: &[&str]) {
    let tokens: Vec<_> = output.split(|c: char| !c.is_alphanumeric()).collect();
    for word in words {
        let count = tokens.iter().filter(|t| *t == word).count();
        assert_eq!(count, 1, "{word:?} appears {count} times:\n{output}");
    }
}

/// Directions (up, down, left, right) a line glyph connects to.
fn links(ch: char) -> [bool; 4] {
    let [u, d, l, r] = match ch {
        '─' => [0, 0, 1, 1],
        '│' => [1, 1, 0, 0],
        '┌' => [0, 1, 0, 1],
        '┐' => [0, 1, 1, 0],
        '└' => [1, 0, 0, 1],
        '┘' => [1, 0, 1, 0],
        '├' => [1, 1, 0, 1],
        '┤' => [1, 1, 1, 0],
        '┬' => [0, 1, 1, 1],
        '┴' => [1, 0, 1, 1],
        '┼' => [1, 1, 1, 1],
        _ => [0, 0, 0, 0],
    };
    [u == 1, d == 1, l == 1, r == 1]
}

/// Follow the line leaving the right side of box `name` and report whether it
/// still reaches an arrowhead. A label painted across the line breaks it.
fn line_reaches_arrow(output: &str, name: &str) -> bool {
    let rows: Vec<Vec<char>> = output.lines().map(|l| l.chars().collect()).collect();
    let middle = format!("│ {name} │");
    let (row, col) = output
        .lines()
        .enumerate()
        .find_map(|(r, line)| {
            let byte = line.find(&middle)?;
            Some((r, line[..byte].chars().count() + middle.chars().count()))
        })
        .unwrap_or_else(|| panic!("no box {name}:\n{output}"));
    let mut seen = std::collections::HashSet::new();
    let mut todo = vec![(row, col)];
    while let Some((r, c)) = todo.pop() {
        let Some(&ch) = rows.get(r).and_then(|cells| cells.get(c)) else {
            continue;
        };
        if ch == '▸' {
            return true;
        }
        if !seen.insert((r, c)) {
            continue;
        }
        let [up, down, left, right] = links(ch);
        let next = [
            (up, r.checked_sub(1), Some(c), 1),
            (down, Some(r + 1), Some(c), 0),
            (left, Some(r), c.checked_sub(1), 3),
            (right, Some(r), Some(c + 1), 2),
        ];
        for (open, nr, nc, back) in next {
            let (true, Some(nr), Some(nc)) = (open, nr, nc) else {
                continue;
            };
            let target = rows.get(nr).and_then(|cells| cells.get(nc)).copied();
            if target.is_some_and(|t| t == '▸' || links(t)[back]) {
                todo.push((nr, nc));
            }
        }
    }
    false
}

/// Review reproduction: a label of three lines used to be painted over the
/// border of `N3` and one of its arrowheads.
const OVER_BOX: &str = "flowchart RL
N0 --> N3
N2 -->|qqqqq<br/>z<br/>y| N3
N1 -->|qqqqqqq<br/>yyyyyyyyy| N3";

#[test]
fn last_resort_label_keeps_boxes_and_arrowheads() {
    for (output, glyphs, tip) in [
        (render(OVER_BOX).unwrap(), &UNICODE, '◂'),
        (render_ascii(OVER_BOX).unwrap(), &ASCII, '<'),
    ] {
        for name in ["N0", "N1", "N2", "N3"] {
            assert_box_intact(&output, name, glyphs);
        }
        assert_eq!(output.matches(tip).count(), 3, "arrowheads:\n{output}");
        assert_words_once(&output, &["qqqqq", "z", "y", "qqqqqqq", "yyyyyyyyy"]);
    }
}

/// Review reproduction: multi-line labels used to be written across the
/// vertical leg of their own edge.
const OWN_LEG: &str = "flowchart LR
A -->|aaaaaa<br/>bbbbbb| D
B --> D
C -->|cccccc<br/>dddddd| D";

#[test]
fn multi_line_label_does_not_cut_its_own_edge() {
    let output = render(OWN_LEG).unwrap();
    for name in ["A", "B", "C", "D"] {
        assert_box_intact(&output, name, &UNICODE);
        assert!(
            name == "D" || line_reaches_arrow(&output, name),
            "edge from {name} is cut:\n{output}"
        );
    }
    assert_eq!(output.matches('▸').count(), 3, "arrowheads:\n{output}");
    assert_words_once(&output, &["aaaaaa", "bbbbbb", "cccccc", "dddddd"]);
}

#[test]
fn multi_line_labels_keep_boxes_in_ascii() {
    let output = render_ascii(OWN_LEG).unwrap();
    for name in ["A", "B", "C", "D"] {
        assert_box_intact(&output, name, &ASCII);
    }
    assert_eq!(output.matches('>').count(), 3, "arrowheads:\n{output}");
    assert_words_once(&output, &["aaaaaa", "bbbbbb", "cccccc", "dddddd"]);
}

/// `marker` must survive as often as the diagram declares it and the label of
/// the other edge must stay whole.
fn assert_markers_survive(source: &str, marker: char, expected: usize, label: &str) {
    let output = render(source).unwrap();
    assert_eq!(
        output.matches(marker).count(),
        expected,
        "{marker} erased:\n{output}"
    );
    assert_words_once(&output, &[label]);
}

#[test]
fn label_leaves_later_circle_marker() {
    let source = "flowchart LR\nA --o C\nA --o D\nB -->|qqqq| C";
    assert_markers_survive(source, '○', 2, "qqqq");
}

#[test]
fn label_leaves_later_cross_marker() {
    let source = "flowchart LR\nB --x C\nB -->|qqqq| D\nA --x D";
    assert_markers_survive(source, '×', 2, "qqqq");
}

#[test]
fn label_leaves_later_back_tip() {
    let source = "flowchart RL\nA <--> C\nA -->|qqqq| B\nA <--> B";
    let output = render(source).unwrap();
    // Two tips per `<-->` edge plus the one of the labelled edge.
    let tips = output.matches(['◂', '▸', '▴', '▾']).count();
    assert_eq!(tips, 5, "tip erased:\n{output}");
    assert_words_once(&output, &["qqqq"]);
}

/// The ASCII rendering of a labelled decision keeps both labels and the back
/// edge's own upward arrowhead.
#[test]
fn labelled_decision_keeps_labels_in_ascii() {
    for direction in ["LR", "RL"] {
        let source = format!(
            "flowchart {direction}\nA[Start] --> B{{Ready?}}\nB -- yes --> C[Ship]\nB -- no --> D[Fix]\nD --> B"
        );
        let output = render_ascii(&source).unwrap();
        assert_words_once(&output, &["yes", "no"]);
        assert_eq!(output.matches('^').count(), 1, "back tip:\n{output}");
    }
}
