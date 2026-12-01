# Flowchart label emphasis (#69)

Scope ceiling: at most 700 runtime lines, at most 12 intentional snapshot changes, zero regressions.

Implement HTML bold/italic tags and Markdown-string emphasis for node and edge labels. Plain output strips only matched supported markup; colored output preserves emphasis alongside existing colors. Unknown and unmatched markup stays literal. Preserve non-flowchart output and existing public entry points.

Validation: exact plain render comparisons; ANSI styles and resets; nested, unknown, unmatched, Unicode, multiline, and edge labels; complete workspace tests, formatting, Clippy and cargo-deny before push.

No implementation PR is open. Issue timeline contains no linked implementation.

## Implementation and evidence

Initial exact geometry and SGR regressions both failed: the reported input retained `<b>Storage</b>` and backticks/asterisks, with oversized boxes. A private label context now strips supported matched markup before layout and carries per-character emphasis into the grid. Public graph models are unchanged; state diagrams bypass this flowchart-only preparation. Ordinary labels avoid graph cloning and metadata allocation.

Eight targeted tests cover exact plain geometry, colored node/edge labels, nested styles, CJK/combining characters, malformed/unknown/empty delimiters, independent fg/bg resets, and automatic/width-budget wrapping. The wrapping test decodes active SGR state and compares all bold alphabetic cells to the source text. Long malformed angle-bracket input exercises bounded parsing. No snapshots changed.

Review found and corrected an accidentally attached grid method doc comment and an empty Markdown delimiter pair that must remain literal. The parser uses iterative token pairing, bounded delimiter lookahead, and skips unknown tag bodies in one pass. No recursive parsing or external dependencies were added.

Scope: approximately 310 added runtime lines, zero snapshot reclassifications, zero observed regressions. Full workspace tests, formatting, Clippy, and cargo-deny passed (existing duplicate-dependency/license warning only). Final post-integration validation is recorded in the PR review report.
