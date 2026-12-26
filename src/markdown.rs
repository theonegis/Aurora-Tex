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

pub fn convert(input: &str, font: &str, size: u8, offsets: &mut Vec<(usize, usize)>) -> String {
    let preferred = if font.is_empty() {
        String::new()
    } else {
        format!("{}, ", literal(font))
    };
    let mut out = format!(
        r#"#set page(paper: "a4")
#set text(size: {size}pt, lang: "zh", font: ({preferred}"Libertinus Serif", "Noto Serif CJK SC", "Songti SC", "Microsoft YaHei", "Noto Sans CJK SC"))
#set par(leading: 0.8em)
"#
    );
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
