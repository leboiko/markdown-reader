//! Regression coverage for #83: edges and labels must not erase class content.
use mermaid_text::{render, render_ascii};

#[test]
fn bypass_preserves_middle_class_and_all_three_arrows() {
    for edges in ["A --> B\nB --> C\nA --> C", "A --> C\nA --> B\nB --> C"] {
        let src = format!("classDiagram\n{edges}");
        for (out, right, down) in [
            (render(&src).unwrap(), '▸', '▾'),
            (render_ascii(&src).unwrap(), '>', 'v'),
        ] {
            assert!(out.contains("  B  "), "{out}");
            assert_eq!(out.matches(right).count(), 1, "{out}");
            assert_eq!(out.matches(down).count(), 2, "{out}");
        }
    }
}

#[test]
fn labelled_bypass_in_second_column_preserves_members() {
    let out = render(
        "classDiagram
Left --> First
First --> Last
Source --> Handler
Handler --> Target
Source --> Target : 转发消息
class Handler {
+process()
-privateField
}",
    )
    .unwrap();
    for text in [
        "Source",
        "Handler",
        "+process()",
        "-privateField",
        "Target",
        "转发消息",
        "First",
    ] {
        assert!(out.contains(text), "missing {text}:\n{out}");
    }
    assert_eq!(out.matches('▾').count(), 5, "{out}");
}

#[test]
fn simultaneous_bypasses_keep_dashed_and_solid_endpoints() {
    let out = render(
        "classDiagram
A --> B
B --> C
C --> D
A ..> C : 间接
A --> D
B --> D",
    )
    .unwrap();
    assert!(out.contains('┆') && out.contains("间接"), "{out}");
    assert_eq!(out.matches(['▾', '▸']).count(), 6, "{out}");
    for text in ["  A  ", "  B  ", "  C  ", "  D  "] {
        assert!(out.contains(text), "{out}");
    }
}

#[test]
fn composition_and_long_labels_stay_outside_unrelated_classes() {
    let out = render(
        "classDiagram
class Owner {
+close()
}
class Client {
+open() Connection
}
class Connection {
-pool: Pool
+read()
}
Owner *-- Pool
Client *-- Connection
Connection --> Pool : 使用共享连接池获取数据库连接",
    )
    .unwrap();
    for text in [
        "Connection",
        "-pool: Pool",
        "+read()",
        "使用共享连接池获取数据库连接",
    ] {
        assert!(out.contains(text), "{out}");
    }
    assert_eq!(out.matches('◆').count(), 2, "{out}");
}
