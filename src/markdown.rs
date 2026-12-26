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

mod flow;
mod style;
pub use flow::Flow;
pub use style::{cjk_family, Style, Template};
use style::{scale, scripts, Decoration};

fn parser(input: &str) -> Parser<'_> {
    Parser::new_ext(
        input,
        Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_TABLES,
    )
}

fn convert(input: &str, style: &Style) -> String {
    let size = style.size;
    let mut out = format!(
        r#"#set text(size: {size}pt, lang: "zh", font: ("Libertinus Serif", "Noto Serif CJK SC", "Songti SC", "Microsoft YaHei", "Noto Sans CJK SC"))
#set par(leading: 0.8em)
#show link: set text(fill: rgb("215fa7"))
"#
    );
    let mut heading = false;
    let mut code = None::<String>;
    let mut links = Vec::new();
    for event in parser(input) {
        match event {
            Event::Start(tag) => match tag {
                Tag::Heading { level, .. } => {
                    heading = true;
                    let level = level as u8;
                    let color = format!("rgb(\"{:06x}\")", style.template.color(false));
                    let decoration = match (level, style.template.decoration()) {
                        (1 | 2, Decoration::Bar) => {
                            format!("stroke: (left: 2.5pt + {color}), inset: (left: 8pt),")
                        }
                        (1 | 2, Decoration::Rule) => {
                            format!("stroke: (bottom: 0.6pt + {color}), inset: (bottom: 4pt),")
                        }
                        _ => String::new(),
                    };
                    let pt = scale(level) * size as f32;
                    out.push_str(&format!("#block(width: 100%, sticky: true, {decoration})[#text(size: {pt}pt, weight: \"bold\", fill: {color})["));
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
                TagEnd::Heading(_) => {
                    heading = false;
                    out.push_str("]]\n\n");
                }
                TagEnd::BlockQuote(_) => out.push_str("]\n\n"),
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
                for (chinese, run) in scripts(&s) {
                    let family = style.family(heading, chinese);
                    let preferred = if family.is_empty() {
                        String::new()
                    } else {
                        format!("{}, ", literal(family))
                    };
                    let fallback = if style.template.serif(heading) {
                        "Libertinus Serif"
                    } else {
                        "DejaVu Sans"
                    };
                    out.push_str(&format!("#text(font: ({preferred}\"{fallback}\", \"Noto Sans CJK SC\", \"Songti SC\", \"Microsoft YaHei\"), {})", literal(run)));
                }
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

// Only explicit exports reach the PDF encoder.
pub fn pdf(input: &str, style: &Style) -> anyhow::Result<Vec<u8>> {
    let dir = tempfile::tempdir()?;
    let src = format!("#set page(paper: \"a4\")\n{}", convert(input, style));
    let (doc, _, _) = crate::typeset::typeset(src, dir.path())?;
    typst_pdf::pdf(&doc, &Default::default()).map_err(|e| anyhow::anyhow!("{e:?}"))
}

impl Template {
    // Small, fixed reference images avoid starting Typst on the settings page.
    // The larger GPUI specimen uses the actual fonts on the current machine.
    pub fn thumbnail(self) -> std::sync::Arc<gpui::Image> {
        use std::sync::{Arc, LazyLock};
        static IMAGES: LazyLock<[Arc<gpui::Image>; 6]> = LazyLock::new(|| {
            Template::ALL.map(|t| {
                let bytes: &[u8] = match t {
                    Template::Classic => include_bytes!("../assets/markdown/classic.png"),
                    Template::Clear => include_bytes!("../assets/markdown/clear.png"),
                    Template::Journal => include_bytes!("../assets/markdown/journal.png"),
                    Template::Azure => include_bytes!("../assets/markdown/azure.png"),
                    Template::Coast => include_bytes!("../assets/markdown/coast.png"),
                    Template::Column => include_bytes!("../assets/markdown/column.png"),
                };
                Arc::new(gpui::Image::from_bytes(
                    gpui::ImageFormat::Png,
                    bytes.to_vec(),
                ))
            })
        });
        IMAGES[self as usize].clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Settings;
    #[test]
    fn body_overrides_keep_template_headings() {
        let s = Settings {
            markdown_template: Template::Coast,
            markdown: "Songti SC".into(),
            markdown_latin: "Georgia".into(),
            markdown_size: 17,
            ..Default::default()
        };
        let style = Style::new(
            &s,
            &[
                "Georgia".into(),
                "Helvetica Neue".into(),
                "Songti SC".into(),
                "PingFang SC".into(),
            ],
        );
        assert_eq!(style.family(true, true), "PingFang SC");
        assert_eq!(style.family(true, false), "Helvetica Neue");
        assert_eq!(style.family(false, false), "Georgia");
        assert_eq!(style.family(false, true), "Songti SC");
        let source = convert("中文 English", &style);
        assert!(
            source.contains("17pt") && source.contains("Georgia") && source.contains("Songti SC")
        );
    }

    #[test]
    fn template_exports() {
        for template in Template::ALL {
            let s = Settings {
                markdown_template: template,
                markdown_size: 9,
                ..Default::default()
            };
            let style = Style::new(
                &s,
                &[
                    "Georgia".into(),
                    "Helvetica Neue".into(),
                    "Songti SC".into(),
                    "PingFang SC".into(),
                ],
            );
            let data = pdf("# 标题 Title\n\n## 小节\n\n**正文** A🌊B 中文\n\n- [x] task\n\n|a|b|\n|---|---|\n|1|2|\n\n#panic(\"x\")", &style).unwrap();
            assert!(data.starts_with(b"%PDF"));
        }
    }
}
