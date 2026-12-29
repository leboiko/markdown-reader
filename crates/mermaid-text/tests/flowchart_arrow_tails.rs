//! Horizontal arrow approaches in a compact, mixed fan-in/fan-out flowchart.
use mermaid_text::{RenderOptions, render_with_options};

#[test]
fn compact_fan_in_keeps_arrow_strokes_and_long_label_clear_of_its_line() {
    let source = "flowchart LR
A[InputFiles<br/>输入文件] --> B[DataPipeline<br/>处理数据]
B --> C[Preview<br/>查看预览结果]
B -->|整理数据、写入报表| D[CSV<br/>导出文件]
E[Validator<br/>数据校验] -->|标注错误行| D
F[ReportTool<br/>报表工具] -->|读取与展示| D";
    let options = RenderOptions {
        gaps_override: Some((3, 4)),
        ..Default::default()
    };
    let out = render_with_options(source, &options).unwrap();
    assert_eq!(out.matches('▸').count(), 5, "{out}");
    assert_eq!(out.matches("─▸").count(), 5, "{out}");
    assert!(
        out.contains("标注错误行") && out.contains("读取与展示"),
        "{out}"
    );
    let rows: Vec<_> = out.lines().collect();
    let row = rows
        .iter()
        .position(|line| line.contains("整理数据、写入报表"))
        .expect("long edge label");
    // Compare display columns rather than UTF-8 offsets or code point counts.
    let last_vertical = |s: &str| {
        s.rsplit_once('│')
            .map(|(prefix, _)| unicode_width::UnicodeWidthStr::width(prefix))
    };
    let column = last_vertical(rows[row + 1]).expect("vertical leg below the label");
    assert_eq!(last_vertical(rows[row]), Some(column), "{out}");
    assert_eq!(last_vertical(rows[row - 1]), Some(column), "{out}");
}
