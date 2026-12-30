use mermaid_text::{parser, render};

#[test]
fn quoted_titles_keep_literal_brackets_and_explicit_ids() {
    for (header, id) in [
        (r#"svc["运行 [A]"]"#, "svc"),
        (r#"svc ["运行 [A]"]"#, "svc"),
        (r#""运行 [A]""#, "运行 [A]"),
    ] {
        let source = format!("flowchart TD\nsubgraph {header}\nA --> B\nend");
        let graph = parser::parse(&source).unwrap();
        assert_eq!(graph.subgraphs[0].id, id);
        assert_eq!(graph.subgraphs[0].label, "运行 [A]");
        let out = render(&source).unwrap();
        assert!(out.contains("╭─运行 [A]─"), "{out}");
    }
}

#[test]
fn ordinary_titles_and_unmatched_quotes_stay_literal() {
    for title in ["Service", r#"a "word" here"#, r#""start"#, r#"end""#, "\""] {
        let source = format!("flowchart TD\nsubgraph svc[{title}]\nA --> B\nend");
        let graph = parser::parse(&source).unwrap();
        assert_eq!(graph.subgraphs[0].label, title);
    }
}
