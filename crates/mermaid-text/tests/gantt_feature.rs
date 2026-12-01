//! Both feature configurations exercise the public entry points.
use mermaid_text::{
    RenderOptions, render, render_ascii, render_ascii_with_width, render_with_options,
    render_with_width,
};

const SOURCE: &str = "gantt\n dateFormat YYYY-MM-DD\n section Phase\n Task :2024-01-01, 3d";

#[test]
fn gantt_feature_controls_every_render_entry_point() {
    let results = [
        render(SOURCE),
        render_with_width(SOURCE, Some(80)),
        render_ascii(SOURCE),
        render_ascii_with_width(SOURCE, Some(80)),
        render_with_options(
            SOURCE,
            &RenderOptions {
                color: true,
                ..Default::default()
            },
        ),
    ];
    #[cfg(feature = "gantt")]
    for (index, result) in results.into_iter().enumerate() {
        let output = result.unwrap();
        let task_line = output.lines().last().unwrap();
        let expected = [
            "  Task            ███  [01-01 → 01-03, 3d]",
            "  Task            ░░░░░░░░░░░██████████████░░░░░░░░░░░  [01-01 → 01-03, 3d]",
            "  Task            ###  [01-01 > 01-03, 3d]",
            "  Task            ...........##############...........  [01-01 > 01-03, 3d]",
            "  Task            ███  [01-01 → 01-03, 3d]",
        ];
        assert_eq!(task_line, expected[index]);
    }
    #[cfg(not(feature = "gantt"))]
    for result in results {
        let error = result.unwrap_err();
        assert_eq!(error.to_string(), "unsupported diagram type: 'gantt'");
        assert!(matches!(error, mermaid_text::Error::UnsupportedDiagram(kind) if kind == "gantt"));
    }
}

#[test]
fn non_gantt_rendering_is_available() {
    let output = render("flowchart LR\n A[Build] --> B[Test]").unwrap();
    assert!(output.contains("│ Build │"));
    assert!(output.contains("│ Test │"));
    assert!(output.contains('▸'));
}

#[cfg(not(feature = "gantt"))]
#[test]
fn disabled_gantt_cli_returns_exact_error_without_output() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new(env!("CARGO_BIN_EXE_mermaid-text"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(SOURCE.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "error: unsupported diagram type: 'gantt'\n"
    );
}
