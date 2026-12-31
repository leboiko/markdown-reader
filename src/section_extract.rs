//! Section extraction: find a named heading and return its content.
//!
//! Used by the `--section` CLI flag to print a single heading section
//! (heading line + body until the next same-or-higher-level heading) to
//! stdout without launching the TUI.

use pulldown_cmark::{Event, Parser, Tag};

use crate::markdown::markdown_options;

/// Parse the ATX heading level of a line (e.g. `## Foo` → `Some(2)`).
///
/// Returns `None` when the line is not a heading.
fn heading_level(line: &str) -> Option<usize> {
    // ATX headings start with 1–6 `#` characters followed by a space or end of
    // line.  Setext-style headings (underline with `===`/`---`) are intentionally
    // not supported here; they are uncommon and the ATX form is sufficient for
    // all practical `--section` use cases.
    let trimmed = line.trim_start_matches('#');
    let hashes = line.len() - trimmed.len();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    // The character immediately after the `#` run must be a space (or the line
    // must end there, which covers `#` on its own — unlikely but valid).
    match trimmed.chars().next() {
        None | Some(' ') => Some(hashes),
        _ => None,
    }
}

/// Extract the heading text from an ATX heading line, stripped of the leading
/// `#` markers and surrounding whitespace.
///
/// Returns an empty string for non-heading lines (should not happen in normal
/// usage since callers guard with [`heading_level`]).
fn heading_text(line: &str) -> &str {
    let without_hashes = line.trim_start_matches('#');
    without_hashes.trim()
}

/// Find the first heading whose text contains `name` (case-insensitive
/// substring match) and return the heading + its body as a `String`.
///
/// # Matching rule
///
/// A heading matches when `heading_text.to_lowercase().contains(name_lower)`.
/// This is a **case-insensitive substring match**: `--section "install"` will
/// match `## Installation`, `### Install guide`, etc.  The first match in
/// document order is used; subsequent matches are ignored.
///
/// # Body extent
///
/// The body runs from the line immediately after the matched heading up to
/// (but not including) the next heading whose level is ≤ the matched heading's
/// level (i.e. same level or a higher-level heading ends the section).
/// If the section extends to the end of the file, all remaining lines are
/// included.
///
/// Only ATX headings at the start of a source line count. Lines inside
/// frontmatter or fenced code blocks cannot start or end a section.
///
/// # Arguments
///
/// * `source` – full markdown source string.
/// * `name`   – heading text to search for (compared case-insensitively).
///
/// # Returns
///
/// `Some(section)` if a matching heading was found; `None` otherwise.
pub fn extract_section(source: &str, name: &str) -> Option<String> {
    let name_lower = name.to_lowercase();

    // Use the same heading events for both boundaries so comments in code or
    // metadata can neither match the query nor truncate the selected section.
    let mut headings = Parser::new_ext(source, markdown_options())
        .into_offset_iter()
        .filter_map(|(event, range)| {
            if !matches!(event, Event::Start(Tag::Heading { .. })) {
                return None;
            }
            // Keep the existing column-zero ATX rule. The parser also emits
            // headings inside lists and block quotes, and Setext headings.
            let start = range.start;
            if start != 0 && !source[..start].ends_with('\n') {
                return None;
            }
            let line = source[range].lines().next()?;
            Some((start, heading_level(line)?, heading_text(line)))
        });

    let (start, level, _) =
        headings.find(|(_, _, text)| text.to_lowercase().contains(&name_lower))?;
    let end = headings
        .find(|(_, next_level, _)| *next_level <= level)
        .map_or(source.len(), |(offset, _, _)| offset);

    // Preserve the original Markdown and trailing newline, normalizing CRLF
    // to LF as in the previous line-based extraction.
    Some(source[start..end].replace("\r\n", "\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A simple two-section document used across several tests.
    fn two_section_doc() -> &'static str {
        "# Title\n\n## Foo\nbody1\n\n## Bar\nbody2\n"
    }

    // ── heading_level ──────────────────────────────────────────────────────────

    #[test]
    fn heading_level_detects_h1_through_h6() {
        assert_eq!(heading_level("# H1"), Some(1));
        assert_eq!(heading_level("## H2"), Some(2));
        assert_eq!(heading_level("###### H6"), Some(6));
    }

    #[test]
    fn heading_level_rejects_non_headings() {
        assert_eq!(heading_level("regular text"), None);
        assert_eq!(heading_level("##no-space"), None); // `##` not followed by space
        assert_eq!(heading_level("####### too many"), None); // 7 hashes
        assert_eq!(heading_level(""), None);
    }

    // ── extract_section ────────────────────────────────────────────────────────

    #[test]
    fn extracts_first_matching_section() {
        let doc = two_section_doc();

        // "Foo" → second heading, body is "body1".
        let foo = extract_section(doc, "Foo").expect("should find Foo");
        assert_eq!(foo, "## Foo\nbody1\n\n");

        // "Bar" → third heading, body is "body2".
        let bar = extract_section(doc, "Bar").expect("should find Bar");
        assert_eq!(bar, "## Bar\nbody2\n");
    }

    #[test]
    fn case_insensitive_substring_match() {
        // Lower-case query matches mixed-case heading.
        // The blank line between heading and body is preserved in the output.
        let doc = "# Features Overview\n\ncontent\n";
        let result = extract_section(doc, "features").expect("should match");
        assert_eq!(result, "# Features Overview\n\ncontent\n");

        // Substring match: "foo" matches "## Foobar".
        let doc2 = "## Foobar\nbody\n";
        let result2 = extract_section(doc2, "foo").expect("should match");
        assert_eq!(result2, "## Foobar\nbody\n");
    }

    #[test]
    fn stops_at_same_or_higher_level_heading() {
        // `# Other` (level 1) terminates `## Sub` (level 2).
        let doc = "# Top\n\n## Sub\nbody\n# Other\n";
        let result = extract_section(doc, "Sub").expect("should find Sub");
        assert_eq!(result, "## Sub\nbody\n");
    }

    #[test]
    fn last_section_extends_to_eof() {
        // "Appendix" is the last heading — everything to EOF is included.
        let doc = "# Introduction\n\nbody\n\n# Appendix\n\nappendix body\n";
        let result = extract_section(doc, "Appendix").expect("should find Appendix");
        assert_eq!(result, "# Appendix\n\nappendix body\n");
    }

    #[test]
    fn no_match_returns_none() {
        let doc = two_section_doc();
        assert!(extract_section(doc, "DoesNotExist").is_none());
    }

    #[test]
    fn first_match_wins_when_multiple_headings_match() {
        // Both "## FooA" and "## FooB" contain "foo".  The first wins.
        let doc = "## FooA\nfirst\n\n## FooB\nsecond\n";
        let result = extract_section(doc, "foo").expect("should match");
        assert_eq!(result, "## FooA\nfirst\n\n");
    }

    #[test]
    fn section_body_may_contain_lower_level_headings() {
        // `### Sub-sub` (level 3) is below the matched `## Section` (level 2),
        // so it stays inside the extracted body.
        let doc = "## Section\n\n### Sub-sub\n\nbody\n\n## Next\n";
        let result = extract_section(doc, "Section").expect("should find Section");
        assert_eq!(result, "## Section\n\n### Sub-sub\n\nbody\n\n");
    }

    #[test]
    fn only_column_zero_atx_headings_delimit_sections() {
        let doc = "## Top\n> # Quoted\n- # Listed\n\n  # Indented\n\nSetext\n======\n";
        assert_eq!(extract_section(doc, "Top").as_deref(), Some(doc));
    }

    #[test]
    fn shorter_fences_do_not_expose_headings() {
        let doc = "## Start\r\n  ~~~~sh\r\n~~~\r\n# Hidden\r\n~~~~\r\n## Next";
        assert_eq!(extract_section(doc, "Hidden"), None);
        assert_eq!(
            extract_section(doc, "Start").as_deref(),
            Some("## Start\n  ~~~~sh\n~~~\n# Hidden\n~~~~\n")
        );
        assert_eq!(extract_section(doc, "Next").as_deref(), Some("## Next"));
    }

    #[test]
    fn unclosed_fence_keeps_comments_in_the_section_through_eof() {
        let doc = "# Intro\n```\n# Hidden";
        assert_eq!(extract_section(doc, "Intro").as_deref(), Some(doc));
        assert_eq!(extract_section(doc, "Hidden"), None);
    }

    // ── Frontmatter (#36) ──────────────────────────────────────────────────────

    /// A YAML comment inside frontmatter looks exactly like an H1 to a
    /// line-based scanner. It must not be matched, and — critically — must not
    /// shadow the real heading of the same name further down the document.
    #[test]
    fn yaml_comment_in_frontmatter_is_not_a_heading() {
        let doc = "---\n# Notes about the draft\ntitle: My Note\n---\n\n# Notes\n\nreal body\n";
        let result = extract_section(doc, "Notes").expect("should find the real `# Notes`");
        assert_eq!(result, "# Notes\n\nreal body\n");
    }

    /// YAML permits `...` as the closing metadata delimiter. The section
    /// scanner must follow the parser's rule so a comment inside that block
    /// cannot shadow the real heading below it.
    #[test]
    fn yaml_ellipsis_closed_frontmatter_is_skipped() {
        let doc = "---\n# Notes in metadata\ntitle: My Note\n...\n\n# Notes\n\nreal body\n";
        let result = extract_section(doc, "Notes").expect("should find the body heading");
        assert_eq!(result, "# Notes\n\nreal body\n");
    }

    /// pulldown-cmark rejects a metadata block whose first body line is blank.
    /// In that case the first heading is ordinary markdown and must remain
    /// visible instead of being skipped by a looser handwritten detector.
    #[test]
    fn blank_first_line_does_not_open_frontmatter() {
        let doc = "---\n\n# Notes\n\nfirst body\n---\n\n# Notes\n\nsecond body\n";
        let result = extract_section(doc, "Notes").expect("should find the first heading");
        assert_eq!(result, "# Notes\n\nfirst body\n---\n\n");
    }

    /// The same for TOML `+++` frontmatter, where `#` is also the comment
    /// marker.
    #[test]
    fn toml_comment_in_frontmatter_is_not_a_heading() {
        let doc = "+++\n# Config section\ntitle = \"x\"\n+++\n\n# Config\n\nreal body\n";
        let result = extract_section(doc, "Config").expect("should find the real `# Config`");
        assert_eq!(result, "# Config\n\nreal body\n");
    }

    /// Frontmatter that never closes is not frontmatter — the document must be
    /// scanned from line 0 so its headings remain findable.
    #[test]
    fn unterminated_frontmatter_does_not_hide_the_document() {
        let doc = "---\ntitle: My Note\n\n# Heading\n\nbody\n";
        let result = extract_section(doc, "Heading").expect("should find `# Heading`");
        assert_eq!(result, "# Heading\n\nbody\n");
    }

    /// A `---` that is not on the first line is a thematic break, not a
    /// frontmatter delimiter, and must not cause any lines to be skipped.
    #[test]
    fn mid_document_dashes_do_not_start_frontmatter() {
        let doc = "# Top\n\n---\n\n# Later\n\nbody\n";
        let result = extract_section(doc, "Top").expect("should find `# Top`");
        assert_eq!(result, "# Top\n\n---\n\n");
    }

    /// Documents without frontmatter must be unaffected: the scan still starts
    /// at line 0.
    #[test]
    fn heading_on_first_line_still_matches() {
        let doc = "# Top\n\nbody\n";
        let result = extract_section(doc, "Top").expect("should find `# Top`");
        assert_eq!(result, "# Top\n\nbody\n");
    }
}
