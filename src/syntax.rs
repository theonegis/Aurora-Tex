//! Color only. Keep glyph metrics, soft wrapping and source offsets unchanged.
use crate::Format;
use std::ops::Range;
use typst::syntax::{SyntaxKind, SyntaxNode};

type Color = [u32; 2];
type Spans = Vec<(Range<usize>, Color)>;
const TITLE: Color = [0x146e79, 0x7bd4d5];
const COMMAND: Color = [0x6547ab, 0xc5adff];
const LITERAL: Color = [0x945220, 0xf6b47e];
const LINK: Color = [0x295fa3, 0x98c5ff];
const COMMENT: Color = [0x627380, 0xa5b6c7];

pub fn colors(format: Format, source: &str) -> Spans {
    let mut spans = Spans::new();
    match format {
        Format::Markdown => {
            use pulldown_cmark::{Event, Parser, Tag};
            for (event, range) in Parser::new(source).into_offset_iter() {
                // A heading or link owns its inline children.
                if spans.last().is_some_and(|(r, _)| r.end > range.start) {
                    continue;
                }
                let color = match event {
                    Event::Start(Tag::Heading { .. }) => TITLE,
                    Event::Start(Tag::Strong | Tag::Emphasis) => COMMAND,
                    Event::Start(Tag::Link { .. } | Tag::Image { .. }) => LINK,
                    Event::Start(Tag::CodeBlock(_)) | Event::Code(_) => LITERAL,
                    Event::Html(_) | Event::InlineHtml(_) => COMMENT,
                    _ => continue,
                };
                if !range.is_empty() {
                    spans.push((range, color));
                }
            }
        }
        Format::Typst => typst_node(&typst::syntax::parse(source), 0, &mut spans),
        Format::Latex => latex(source, &mut spans),
    }
    spans
}

fn typst_node(node: &SyntaxNode, start: usize, out: &mut Spans) {
    use SyntaxKind::*;
    let color = match node.kind() {
        Heading => TITLE,
        LineComment | BlockComment => COMMENT,
        Raw | Equation | Str => LITERAL,
        Label | Link | Ref => LINK,
        Hash | Ident | Strong | Emph | ListMarker | EnumMarker => COMMAND,
        kind if kind.is_keyword() => COMMAND,
        _ => {
            let mut offset = start;
            for child in node.children() {
                typst_node(child, offset, out);
                offset += child.len();
            }
            return;
        }
    };
    if node.len() > 0 {
        out.push((start..start + node.len(), color));
    }
}

// Scan TeX control words and symbols separately so escaped % and $ stay literal.
fn latex(source: &str, out: &mut Spans) {
    let mut chars = source.char_indices().peekable();
    while let Some((start, c)) = chars.next() {
        let color = match c {
            '%' => {
                while chars.next_if(|&(_, c)| c != '\n').is_some() {}
                COMMENT
            }
            '\\' => {
                if chars.peek().is_some_and(|(_, c)| c.is_ascii_alphabetic()) {
                    while chars
                        .next_if(|&(_, c)| c.is_ascii_alphabetic() || c == '@')
                        .is_some()
                    {}
                } else {
                    chars.next();
                }
                let end = chars.peek().map_or(source.len(), |p| p.0);
                match &source[start + 1..end] {
                    "chapter" | "section" | "subsection" | "subsubsection" | "title" | "part" => {
                        TITLE
                    }
                    "label" | "ref" | "eqref" | "cite" | "input" | "include" => LINK,
                    _ => COMMAND,
                }
            }
            '$' | '&' | '^' | '_' => LITERAL,
            _ => continue,
        };
        let end = chars.peek().map_or(source.len(), |p| p.0);
        out.push((start..end, color));
    }
}

#[test]
fn unicode_ranges_and_escaped_comments() {
    for (format, source, title) in [
        (Format::Markdown, "# 极光 **湖泊**\n\n`代码` 🌊", "极光"),
        (
            Format::Typst,
            "= 极光\n#set text(size: 12pt) // 湖泊🌊",
            "极光",
        ),
        (
            Format::Latex,
            "\\section{湖泊} 🌊 10\\% % 注释\n$y$",
            "section",
        ),
    ] {
        let spans = colors(format, source);
        assert!(spans.len() >= 2);
        let mut end = 0;
        for (r, _) in &spans {
            assert!(r.start >= end && !source[r.clone()].is_empty());
            end = r.end;
        }
        assert_eq!(spans[0].1, TITLE);
        assert!(source[spans[0].0.clone()].contains(title));
        if format == Format::Latex {
            let comments = spans
                .iter()
                .filter(|(_, c)| *c == COMMENT)
                .map(|(r, _)| &source[r.clone()])
                .collect::<Vec<_>>();
            assert_eq!(comments, vec!["% 注释"]);
        }
    }
}
