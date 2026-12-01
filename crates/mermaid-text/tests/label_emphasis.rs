use mermaid_text::{RenderOptions, render, render_with_options};

#[test]
fn matched_markup_has_exact_plain_geometry() {
    let rich = "flowchart LR; A[\"<b>Storage</b>\"] -->|\"`*via*`\"| B[\"`**Admin** *form*`\"]";
    let plain = "flowchart LR; A[Storage] -->|via| B[Admin form]";
    assert_eq!(render(rich).unwrap(), render(plain).unwrap());
}

#[test]
fn colored_labels_include_bold_and_italic() {
    let output = render_with_options(
        "flowchart LR; A[\"<b>Storage</b>\"] --> B[\"`**Admin** *form*`\"]",
        &RenderOptions {
            color: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(output.contains("\x1b[1mStorage\x1b[0m"), "{output:?}");
    assert!(output.contains("\x1b[1mAdmin\x1b[0m"), "{output:?}");
    assert!(output.contains("\x1b[3mform\x1b[0m"), "{output:?}");
}

fn strip_sgr(input: &str) -> String {
    let mut result = String::new();
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            assert_eq!(chars.next(), Some('['));
            for c in chars.by_ref() {
                if c == 'm' {
                    break;
                }
            }
        } else {
            result.push(ch);
        }
    }
    result
}

#[test]
fn nested_unicode_multiline_and_edge_emphasis_preserve_plain_output() {
    let rich = "flowchart LR; A[\"<strong>漢é <em>nested</em><br/>second</strong>\"] -->|\"`__bold__ _italic_`\"| B[\"`***both***`\"]";
    let plain = "flowchart LR; A[\"漢é nested<br/>second\"] -->|bold italic| B[both]";
    for ascii in [false, true] {
        let options = RenderOptions {
            color: true,
            ascii,
            ..Default::default()
        };
        let output = render_with_options(rich, &options).unwrap();
        let expected = render_with_options(
            plain,
            &RenderOptions {
                color: false,
                ..options
            },
        )
        .unwrap();
        assert_eq!(strip_sgr(&output).trim_end(), expected.trim_end());
        assert!(output.contains("\x1b[1m漢é "));
        assert!(output.contains("\x1b[1m\x1b[3mnested\x1b[0m"));
        assert!(output.contains("\x1b[1m\x1b[3mboth\x1b[0m"));
        assert!(output.contains("\x1b[1mbold\x1b[0m"));
        assert!(output.contains("\x1b[3mitalic\x1b[0m"));
    }
}

#[test]
fn unknown_unmatched_and_ordinary_markdown_stay_literal() {
    for label in [
        "<b>open",
        "close</em>",
        "<unknown>x</unknown>",
        "**ordinary** a_b",
        "`**open`",
        "`word_in_word`",
        "`<unknown attr='*'>x</unknown>`",
    ] {
        let output = render(&format!("flowchart LR; A[\"{label}\"]")).unwrap();
        let expected = label
            .strip_prefix('`')
            .and_then(|s| s.strip_suffix('`'))
            .unwrap_or(label);
        assert!(
            output.contains(&format!("│ {expected} │")),
            "{label}: {output:?}"
        );
        assert!(!output.contains('\x1b'));
    }
}

#[test]
fn color_resets_restore_foreground_background_and_do_not_style_padding() {
    let output = render_with_options(
        "flowchart LR; A[\"x<b>bold<i>both</i></b>z\"]; style A fill:#010203,color:#040506",
        &RenderOptions {
            color: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        output.contains("\x1b[0m\x1b[38;2;4;5;6m\x1b[48;2;1;2;3m\x1b[1mbold"),
        "{output:?}"
    );
    assert!(
        output.contains("\x1b[1m\x1b[3mboth\x1b[0m\x1b[38;2;4;5;6m\x1b[48;2;1;2;3mz "),
        "{output:?}"
    );
}

#[test]
fn styles_survive_automatic_and_budget_wrapping() {
    let text = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda";
    let rich = format!("flowchart LR; A[\"<b>{text}</b>\"] --> B[end]");
    let plain = format!("flowchart LR; A[\"{text}\"] --> B[end]");
    for width in [None, Some(35), Some(20)] {
        let output = render_with_options(
            &rich,
            &RenderOptions {
                color: true,
                max_width: width,
                ..Default::default()
            },
        )
        .unwrap();
        let expected = render_with_options(
            &plain,
            &RenderOptions {
                max_width: width,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(strip_sgr(&output).trim_end(), expected.trim_end());
        assert_eq!(
            bold_letters(&output),
            text.chars()
                .filter(|c| c.is_alphabetic())
                .collect::<String>()
        );
    }
}

// Decode active SGR attributes, verifying every rendered alphabetic cell rather
// than merely checking that a style escape appears somewhere on its row.
fn bold_letters(input: &str) -> String {
    let mut chars = input.chars();
    let mut bold = false;
    let mut letters = String::new();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            assert_eq!(chars.next(), Some('['));
            let mut code = String::new();
            for c in chars.by_ref() {
                if c == 'm' {
                    break;
                }
                code.push(c);
            }
            match code.as_str() {
                "0" => bold = false,
                "1" => bold = true,
                _ => {}
            }
        } else if bold && ch.is_alphabetic() {
            letters.push(ch);
        }
    }
    letters
}

#[test]
fn malformed_and_long_delimiter_runs_do_not_panic_or_drop_literal_text() {
    for label in [
        "<b><i>x</b></i>",
        "<b><b>x</b>y</b>",
        "`**a *b**`",
        "`***both***`",
        "`__漢__ _é_`",
    ] {
        let plain = render(&format!("flowchart LR; A[\"{label}\"]")).unwrap();
        let colored = render_with_options(
            &format!("flowchart LR; A[\"{label}\"]"),
            &RenderOptions {
                color: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(strip_sgr(&colored).trim_end(), plain.trim_end());
    }
    let brackets = "<".repeat(20_000);
    let output = render(&format!("flowchart LR; A[\"{brackets}\"]")).unwrap();
    assert!(output.contains(&brackets));
}

#[test]
fn empty_markdown_delimiters_stay_literal() {
    let output = render("flowchart LR; A[\"`****`\"]").unwrap();
    assert!(output.contains("│ **** │"), "{output:?}");
}
