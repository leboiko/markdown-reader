//! Private flowchart label formatting; geometry always consumes plain text.
use std::collections::HashMap;

use crate::{Graph, layout::grid::Grid};
use unicode_width::UnicodeWidthChar;

#[derive(Clone, Default)]
pub(crate) struct Label {
    pub text: String,
    // One attribute bitset per Unicode scalar: bold = 1, italic = 2.
    styles: Vec<u8>,
}

#[derive(Default)]
pub(crate) struct Labels {
    pub nodes: HashMap<String, Label>,
    pub edges: HashMap<usize, Label>,
}

impl Labels {
    pub fn prepare(graph: &mut Graph) -> Self {
        let mut labels = Self::default();
        for node in &mut graph.nodes {
            if !potential_markup(&node.label) {
                continue;
            }
            let label = Label::parse(&node.label);
            if node.label != label.text {
                node.label = crate::parser::flowchart::wrap_plain_label(&label.text);
                labels.nodes.insert(node.id.clone(), label);
            }
        }
        for (index, edge) in graph.edges.iter_mut().enumerate() {
            if let Some(text) = &mut edge.label {
                if !potential_markup(text) {
                    continue;
                }
                let label = Label::parse(text);
                if *text != label.text {
                    *text = crate::parser::flowchart::wrap_plain_label(&label.text);
                    labels.edges.insert(index, label);
                }
            }
        }
        labels
    }
}

pub(crate) fn potential_markup(text: &str) -> bool {
    text.contains('<') || (text.starts_with('`') && text.ends_with('`'))
}

#[derive(Clone)]
struct Token {
    start: usize,
    end: usize,
    kind: &'static str,
    style: u8,
    opening: bool,
    paired: bool,
}

impl Label {
    pub fn parse(input: &str) -> Self {
        let markdown = input.starts_with('`') && input.ends_with('`') && input.len() >= 2;
        let text = if markdown {
            &input[1..input.len() - 1]
        } else {
            input
        };
        let mut tokens: Vec<Token> = Vec::new();
        let mut stack: Vec<usize> = Vec::new();
        let mut cursor = 0;
        while cursor < text.len() {
            let rest = &text[cursor..];
            let html = [
                ("<b>", "b", 1, true),
                ("</b>", "b", 1, false),
                ("<strong>", "strong", 1, true),
                ("</strong>", "strong", 1, false),
                ("<i>", "i", 2, true),
                ("</i>", "i", 2, false),
                ("<em>", "em", 2, true),
                ("</em>", "em", 2, false),
            ]
            .into_iter()
            .find(|(tag, ..)| rest.starts_with(tag));
            let mut candidate =
                html.map(|(tag, kind, style, opening)| (tag.len(), kind, style, opening));
            if candidate.is_none() && markdown && (rest.starts_with('*') || rest.starts_with('_')) {
                let marker = rest.as_bytes()[0];
                let run = rest.bytes().take(2).take_while(|&b| b == marker).count();
                let top = stack.last().map(|&i| &tokens[i]);
                let closing = top.filter(|t| t.kind.as_bytes()[0] == marker && t.kind.len() <= run);
                let len = closing.map_or(run.min(2), |t| t.kind.len());
                let kind = match (marker, len) {
                    (b'*', 2) => "**",
                    (b'_', 2) => "__",
                    (b'*', _) => "*",
                    _ => "_",
                };
                let before = text[..cursor].chars().next_back();
                let after = text[cursor + len..].chars().next();
                let intraword = marker == b'_'
                    && before.is_some_and(char::is_alphanumeric)
                    && after.is_some_and(char::is_alphanumeric);
                let opening = closing.is_none();
                let valid = !intraword
                    && if opening {
                        after.is_some_and(|c| !c.is_whitespace())
                    } else {
                        before.is_some_and(|c| !c.is_whitespace())
                    };
                if valid {
                    candidate = Some((len, kind, if len == 2 { 1 } else { 2 }, opening));
                }
            }
            if let Some((len, kind, style, opening)) = candidate {
                let index = tokens.len();
                let paired = !opening
                    && stack.last().is_some_and(|&i| {
                        tokens[i].kind == kind && (html.is_some() || tokens[i].end < cursor)
                    });
                if paired {
                    if let Some(i) = stack.pop() {
                        tokens[i].paired = true;
                    }
                } else if opening {
                    stack.push(index);
                }
                tokens.push(Token {
                    start: cursor,
                    end: cursor + len,
                    kind,
                    style,
                    opening,
                    paired,
                });
                cursor += len;
            } else {
                // Unknown HTML tags are literal, including any Markdown delimiters inside.
                let len = if rest.starts_with('<') {
                    Some(rest.find('>').map_or(rest.len(), |i| i + 1))
                } else {
                    None
                };
                cursor += len.unwrap_or_else(|| rest.chars().next().map_or(1, char::len_utf8));
            }
        }
        let mut result = Self::default();
        let mut active = [0usize; 2];
        let mut cursor = 0;
        for token in tokens.into_iter().filter(|t| t.paired) {
            result.append(&text[cursor..token.start], active);
            let slot = usize::from(token.style == 2);
            if token.opening {
                active[slot] += 1;
            } else {
                active[slot] = active[slot].saturating_sub(1);
            }
            cursor = token.end;
        }
        result.append(&text[cursor..], active);
        result
    }

    fn append(&mut self, text: &str, active: [usize; 2]) {
        self.text.push_str(text);
        let style = u8::from(active[0] > 0) | (u8::from(active[1] > 0) << 1);
        self.styles.extend(text.chars().map(|_| style));
    }

    /// Follow the rendered text through soft wrapping (which only removes whitespace).
    pub fn paint(&self, grid: &mut Grid, lines: &[(usize, usize, &str)]) {
        let mut source = self.text.chars().zip(&self.styles).peekable();
        for &(start_col, row, text) in lines {
            let mut col = start_col;
            for ch in text.chars() {
                while source
                    .peek()
                    .is_some_and(|(c, _)| *c != ch && c.is_whitespace())
                {
                    source.next();
                }
                let style = source.next().map_or(0, |(_, &style)| style);
                let width = ch.width().unwrap_or(0);
                for offset in 0..width {
                    grid.set_emphasis(col + offset, row, style);
                }
                col += width;
            }
        }
    }
}
