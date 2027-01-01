//! Paragraph actions preserve the selected source and produce one undo step.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Alignment {
    Left,
    Center,
    Right,
    Justify,
}
use Alignment::*;

pub const ALIGNMENTS: [(Alignment, &str); 4] = [
    (Left, "左对齐"),
    (Center, "居中"),
    (Right, "右对齐"),
    (Justify, "两端对齐"),
];

fn wrappers(format: Format, alignment: Alignment) -> (&'static str, &'static str) {
    match (format, alignment) {
        (Format::Latex, Left) => ("\\begin{flushleft}\n", "\n\\end{flushleft}"),
        (Format::Latex, Center) => ("\\begin{center}\n", "\n\\end{center}"),
        (Format::Latex, Right) => ("\\begin{flushright}\n", "\n\\end{flushright}"),
        (Format::Latex, Justify) => (
            "{\\par\\leftskip=0pt\\rightskip=0pt\\parfillskip=0pt plus 1fil\\relax\n",
            "\n\\par}",
        ),
        (Format::Typst, Left) => ("#align(left)[", "]"),
        (Format::Typst, Center) => ("#align(center)[", "]"),
        (Format::Typst, Right) => ("#align(right)[", "]"),
        (Format::Typst, Justify) => ("#par(justify: true)[", "]"),
        (Format::Markdown, _) => ("", ""),
    }
}

fn align(text: &str, format: Format, target: Alignment) -> String {
    for (style, _) in ALIGNMENTS {
        let (a, b) = wrappers(format, style);
        if let Some(inner) = text.strip_prefix(a).and_then(|s| s.strip_suffix(b)) {
            if target == style {
                return inner.to_owned();
            }
            let (l, r) = wrappers(format, target);
            return format!("{l}{inner}{r}");
        }
    }
    let (l, r) = wrappers(format, target);
    format!("{l}{text}{r}")
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Marker {
    Decimal,
    Parenthesis,
    Lower,
    Upper,
    Roman,
    UpperRoman,
    Disc,
    Circle,
    Square,
    Dash,
}
use Marker::*;
pub const NUMBERS: [(Marker, &str); 6] = [
    (Decimal, "1."),
    (Parenthesis, "1)"),
    (Lower, "a)"),
    (Upper, "A."),
    (Roman, "i."),
    (UpperRoman, "I."),
];
pub const BULLETS: [(Marker, &str); 4] = [(Disc, "●"), (Circle, "○"), (Square, "▪"), (Dash, "–")];

impl Marker {
    fn parts(self, format: Format) -> (String, &'static str, &'static str) {
        let (numbered, label, tex) = match self {
            Decimal => (true, "1.", ""),
            Parenthesis => (true, "1)", r"\arabic{enumi})"),
            Lower => (true, "a)", r"\alph{enumi})"),
            Upper => (true, "A.", r"\Alph{enumi}."),
            Roman => (true, "i.", r"\roman{enumi}."),
            UpperRoman => (true, "I.", r"\Roman{enumi}."),
            Disc => (false, "●", ""),
            Circle => (false, "○", r"\(\circ\)"),
            Square => (false, "▪", r"\rule{0.45em}{0.45em}"),
            Dash => (false, "–", r"\textendash"),
        };
        match format {
            Format::Latex => {
                let (env, cmd, end) = if numbered {
                    ("enumerate", "labelenumi", "\n\\end{enumerate}")
                } else {
                    ("itemize", "labelitemi", "\n\\end{itemize}")
                };
                let mut start = format!("\\begin{{{env}}}\n");
                if !tex.is_empty() {
                    start.push_str(&format!("  \\renewcommand{{\\{cmd}}}{{{tex}}}\n"));
                }
                (start, "  \\item ", end)
            }
            Format::Typst if !tex.is_empty() => {
                let (rule, item) = if numbered {
                    (format!("enum(numbering: \"{label}\")"), "  + ")
                } else {
                    (format!("list(marker: [{label}])"), "  - ")
                };
                (format!("#block[\n  #set {rule}\n"), item, "\n]")
            }
            _ => (
                String::new(),
                match (numbered, format) {
                    (false, _) => "- ",
                    (true, Format::Markdown) => "1. ",
                    _ => "+ ",
                },
                "",
            ),
        }
    }
}

fn list(format: Format, target: Marker, text: &str) -> String {
    let mut plain = text.to_owned();
    // Only unwrap an entire list in our own syntax. Leave nested or mixed source intact.
    for (style, _) in NUMBERS.into_iter().chain(BULLETS) {
        let (open, item, close) = style.parts(format);
        let Some(inner) = text.strip_prefix(&open).and_then(|s| s.strip_suffix(close)) else {
            continue;
        };
        if inner
            .lines()
            .all(|s| s.trim().is_empty() || s.starts_with(item))
        {
            plain = inner
                .split('\n')
                .map(|s| s.strip_prefix(item).unwrap_or(s))
                .collect::<Vec<_>>()
                .join("\n");
            if target == style {
                return plain;
            }
            break;
        }
    }
    let (start, prefix, end) = target.parts(format);
    let items = plain
        .split('\n')
        .map(|line| {
            if line.trim().is_empty() {
                line.to_owned()
            } else {
                format!("{prefix}{line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!("{start}{items}{end}")
}

// Editing a single item should change its whole list. Restrict expansion to
// simple consecutive items and the exact wrappers generated by this panel.
fn enclosing_list(
    value: &str,
    range: std::ops::Range<usize>,
    format: Format,
    newline: &str,
) -> std::ops::Range<usize> {
    let mut start = value[..range.start].rfind('\n').map_or(0, |i| i + 1);
    let mut end = value[range.end..]
        .find('\n')
        .map_or(value.len(), |i| range.end + i);
    end = value[..end].trim_end_matches('\r').len();
    for (style, _) in NUMBERS.into_iter().chain(BULLETS) {
        let (open, item, close) = style.parts(format);
        if !value[start..end].starts_with(item)
            || !value[start..end].lines().all(|s| s.starts_with(item))
        {
            continue;
        }
        while let Some(before) = value[..start].strip_suffix(newline) {
            let prev = before.rfind('\n').map_or(0, |i| i + 1);
            if !before[prev..].starts_with(item) {
                break;
            }
            start = prev;
        }
        while let Some(after) = value[end..]
            .strip_prefix(newline)
            .filter(|s| s.starts_with(item))
        {
            end += newline.len() + after.lines().next().unwrap().len();
        }
        let open = open.replace('\n', newline);
        let close = close.replace('\n', newline);
        if value[..start].ends_with(&open) && value[end..].starts_with(&close) {
            return start - open.len()..end + close.len();
        }
    }
    range
}

impl Workspace {
    pub fn paragraph(
        &mut self,
        kind: BlockSnippet,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        use BlockSnippet::*;
        let format = self.format;
        let e = self.editor.read(cx);
        anyhow::ensure!(!e.is_composing(), "{}", self.tr("请先完成输入法选词。"));
        let value = e.value();
        let mut range = e.selected_byte_range();
        let newline = if value.contains("\r\n") { "\r\n" } else { "\n" };
        let body = if format == Format::Latex && matches!(kind, Align(_) | List(_)) {
            let body = objects::document_body(&objects::latex_code(&value));
            range = objects::body_range(&body, range)?;
            body
        } else {
            0..value.len()
        };
        if matches!(kind, List(_)) {
            range = enclosing_list(&value, range, format, newline);
        }
        if range.is_empty() && matches!(kind, Align(_) | Heading(_) | List(_) | Quote) {
            let start = value[..range.start].rfind('\n').map_or(0, |n| n + 1);
            let end = value[range.start..]
                .find('\n')
                .map_or(value.len(), |n| range.start + n);
            let start = start.max(body.start);
            let end = end.min(body.end);
            if !value[start..end].trim().is_empty() {
                range = start..end;
            }
        }
        if matches!(kind, CrossRef) || (range.is_empty() && !matches!(kind, Align(_) | List(_))) {
            self.insert_text_snippet(block_snippet(format, kind).to_owned(), w, cx);
            return Ok(());
        }
        let raw = &value[range.clone()];
        let trimmed = raw.trim_end_matches(['\n', '\r']);
        range.end = range.start + trimmed.len();
        let plain = trimmed.replace("\r\n", "\n");
        let blank = plain.trim().is_empty() && matches!(kind, List(_) | Align(_));
        let label = if matches!(kind, List(_)) {
            format!("{} 1", self.tr("列表项"))
        } else {
            self.tr("正文内容").to_owned()
        };
        let placeholder = if matches!(kind, List(_)) {
            format!("{label}\n{} 2", self.tr("列表项"))
        } else {
            label.clone()
        };
        let text = if blank { &placeholder } else { &plain };
        let formatted = match kind {
            Align(style) => align(text, format, style),
            List(style) => list(format, style, text),
            Heading(_) | Quote | MathBlock | CodeBlock => {
                let template = block_snippet(format, kind).trim_end();
                let placeholder = match kind {
                    Heading(1) => "标题",
                    Heading(2) => "小节标题",
                    Heading(_) => "子标题",
                    Quote => "引用内容",
                    MathBlock => {
                        if format == Format::Typst {
                            "E = m c^2"
                        } else {
                            "E = mc^2"
                        }
                    }
                    _ => "代码内容",
                };
                if kind == Quote && format == Format::Markdown {
                    text.split('\n')
                        .map(|line| format!("> {line}"))
                        .collect::<Vec<_>>()
                        .join("\n")
                } else {
                    template.replacen(placeholder, text, 1)
                }
            }
            CrossRef => unreachable!(),
        }
        .replace('\n', newline);
        let start = range.start;
        let selection = if blank {
            let off = formatted.find(&label).unwrap_or(0);
            start + off..start + off + label.len()
        } else {
            start..start + formatted.len()
        };
        self.panels[1] = true;
        self.editor.update(cx, |e, cx| {
            e.replace_bytes(range, &formatted, w, cx);
            e.select_bytes(selection, w, cx);
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::prelude::v1::test;
    #[test]
    fn lists_and_alignment_toggle_without_nesting() {
        for format in [Format::Latex, Format::Typst] {
            let raw = "第一项\n第二项";
            for (style, _) in NUMBERS.into_iter().chain(BULLETS) {
                let styled = list(format, style, raw);
                assert_eq!(list(format, style, &styled), raw);
                for (other, _) in NUMBERS.into_iter().chain(BULLETS) {
                    if style != other {
                        assert_eq!(list(format, other, &styled), list(format, other, raw));
                    }
                }
            }
            let centered = align(raw, format, Center);
            assert_eq!(align(&centered, format, Right), align(raw, format, Right));
            assert_eq!(align(&centered, format, Center), raw);
        }
    }

    #[test]
    fn caret_in_one_item_finds_whole_list() {
        for format in [Format::Latex, Format::Typst] {
            for (style, _) in NUMBERS.into_iter().chain(BULLETS) {
                for newline in ["\n", "\r\n"] {
                    let full = list(format, style, "One\nTwo\n三").replace('\n', newline);
                    let doc = format!("Text{newline}{full}{newline}Other");
                    let i = doc.find("Two").unwrap() + 1;
                    let found = enclosing_list(&doc, i..i, format, newline);
                    assert_eq!(&doc[found], full);
                }
            }
        }
    }

    fn compile_styles(format: Format) {
        let mut body = String::new();
        for (marker, _) in NUMBERS.into_iter().chain(BULLETS) {
            body.push_str(&list(format, marker, "Alpha\nBeta"));
            body.push_str("\n\n");
        }
        for (alignment, _) in ALIGNMENTS {
            body.push_str(&align("Text", format, alignment));
            body.push_str("\n\n");
        }
        if format == Format::Latex {
            body = format!(
                "\\documentclass{{article}}\n\\begin{{document}}\n{body}\n\\end{{document}}"
            );
        }
        engine::compile(format, body, None, None).unwrap();
    }
    #[test]
    fn typst_compiles_all_styles() {
        compile_styles(Format::Typst);
    }
    #[test]
    #[ignore = "requires a local TeX installation"]
    fn latex_compiles_all_styles() {
        compile_styles(Format::Latex);
    }
}
