use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

// User content is always passed as a string argument, never parsed as Typst code.
fn literal(text: &str) -> String {
    let mut out = String::from("\"");
    for ch in text.chars() {
        match ch {
            '"' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => (),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn style(font: &str, size: u8) -> String {
    let preferred = if font.is_empty() {
        String::new()
    } else {
        format!("{}, ", literal(font))
    };
    format!(
        r#"#set text(size: {size}pt, lang: "zh", font: ({preferred}"Libertinus Serif", "Noto Serif CJK SC", "Songti SC", "Microsoft YaHei", "Noto Sans CJK SC"))
#set par(leading: 0.8em)
"#
    )
}

pub fn convert(input: &str, font: &str, size: u8, offsets: &mut Vec<(usize, usize)>) -> String {
    let mut out = format!("#set page(paper: \"a4\")\n{}", style(font, size));
    let mut code = None::<String>;
    let mut links = Vec::new();
    let options =
        Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_TABLES;
    let starts: Vec<_> = input.match_indices('\n').map(|(n, _)| n).collect();
    for (event, range) in Parser::new_ext(input, options).into_offset_iter() {
        offsets.push((out.len(), starts.partition_point(|&n| n < range.start)));
        match event {
            Event::Start(tag) => match tag {
                Tag::Heading { level, .. } => {
                    out.push_str(&format!("#heading(level: {})[", level as u8))
                }
                Tag::Strong => out.push_str("#strong["),
                Tag::Emphasis => out.push_str("#emph["),
                Tag::Strikethrough => out.push_str("#strike["),
                Tag::BlockQuote(_) => out.push_str("#quote(block: true)["),
                Tag::List(Some(n)) => out.push_str(&format!("#enum(start: {n}, ")),
                Tag::List(None) => out.push_str("#list("),
                Tag::Item | Tag::TableCell => out.push('['),
                Tag::Table(columns) => {
                    out.push_str(&format!("#table(columns: {}, ", columns.len()))
                }
                Tag::CodeBlock(_) => code = Some(String::new()),
                Tag::Link { dest_url, .. } => {
                    let active = ["https://", "http://", "mailto:"]
                        .iter()
                        .any(|s| dest_url.starts_with(s));
                    links.push(active);
                    if active {
                        out.push_str(&format!("#link({})[", literal(&dest_url)));
                    }
                }
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Heading(_) | TagEnd::BlockQuote(_) => out.push_str("]\n\n"),
                TagEnd::Strong | TagEnd::Emphasis | TagEnd::Strikethrough => out.push(']'),
                TagEnd::Link if links.pop() == Some(true) => out.push(']'),
                TagEnd::List(_) | TagEnd::Table => out.push_str(")\n\n"),
                TagEnd::Item | TagEnd::TableCell => out.push_str("], "),
                TagEnd::Paragraph => out.push_str("\n\n"),
                TagEnd::CodeBlock => out.push_str(&format!(
                    "#raw({}, block: true)\n\n",
                    literal(&code.take().unwrap_or_default())
                )),
                _ => {}
            },
            Event::Text(s) if code.is_some() => code.as_mut().unwrap().push_str(&s),
            Event::Text(s) | Event::Html(s) | Event::InlineHtml(s) => {
                out.push_str(&format!("#text({})", literal(&s)))
            }
            Event::Code(s) => out.push_str(&format!("#raw({})", literal(&s))),
            Event::SoftBreak => out.push(' '),
            Event::HardBreak => out.push_str("#linebreak()"),
            Event::Rule => out.push_str("#line(length: 100%)\n\n"),
            Event::TaskListMarker(done) => out.push_str(if done { "☑ " } else { "☐ " }),
            _ => {}
        }
    }
    out
}

// Use the same font ordering, fallback and point units as exported Markdown.
// A content-sized page prevents either the text or the last line being clipped.
pub fn specimen(font: &str, size: u8) -> anyhow::Result<(Vec<u8>, bool)> {
    let dir = tempfile::tempdir()?;
    let text = format!(
        r#"#set page(width: 432pt, height: auto, margin: 0pt, fill: white)
{}晨光落在湖面上，远山渐渐清晰。\
Aurora over the lake · Aa Bb 0123456789"#,
        style(font, size)
    );
    let (doc, warnings, _) = crate::typeset::typeset(text, dir.path())?;
    let missing = !font.is_empty()
        && warnings.iter().any(|i| {
            i.detail.contains("unknown font family")
                && i.detail.to_lowercase().contains(&font.to_lowercase())
        });
    let page = doc
        .pages
        .first()
        .ok_or_else(|| anyhow::anyhow!("Empty sample"))?;
    Ok((typst_render::render(page, 8. / 3.).encode_png()?, missing))
}

#[test]
fn specimen_respects_font_and_size() {
    let (a, _) = specimen("Libertinus Serif", 11).unwrap();
    let (b, _) = specimen("New Computer Modern", 11).unwrap();
    let (large, _) = specimen("Libertinus Serif", 40).unwrap();
    assert_ne!(a, b);
    assert!(crate::engine::aspect(&large) > crate::engine::aspect(&a) * 3.);
    assert!(specimen("Aurora Missing Family", 12).unwrap().1);
}
