// One scroll child per block. GPUI measures the actual wrapped text at the
// current pane width, so zoom changes the type size without scaling an image.
use super::{
    parser,
    style::{scale, scripts, Decoration},
    Style,
};
use crate::{anchors::Anchor, view::column, Workspace};
use gpui::{prelude::FluentBuilder, *};
use pulldown_cmark::{Event, Tag, TagEnd};

#[derive(Default, Clone, Copy)]
struct Marks {
    strong: usize,
    em: usize,
    strike: usize,
    link: bool,
    code: bool,
}

#[derive(Default)]
struct Cell {
    text: String,
    spans: Vec<(usize, Marks, bool)>,
}

impl Cell {
    fn append(&mut self, text: &str, marks: Marks) {
        self.text.push_str(text);
        for (cjk, part) in scripts(text) {
            self.spans.push((part.len(), marks, cjk));
        }
    }
    fn rich(&self, style: &Style, block: &Block, dark: bool) -> StyledText {
        let title = block.level != 0;
        let runs = self
            .spans
            .iter()
            .map(|&(len, m, cjk)| {
                let family = style.family(title, cjk);
                let mut face = font(
                    if (m.code || block.code) && !cjk {
                        if cfg!(target_os = "macos") {
                            "Menlo"
                        } else if cfg!(target_os = "windows") {
                            "Consolas"
                        } else {
                            "DejaVu Sans Mono"
                        }
                    } else if family.is_empty() {
                        ".SystemUIFont"
                    } else {
                        family
                    }
                    .to_owned(),
                );
                if title || m.strong > 0 || block.header {
                    face = face.bold();
                }
                if m.em > 0 {
                    face = face.italic();
                }
                let color = if m.link {
                    if dark {
                        0x88baff
                    } else {
                        0x215fa7
                    }
                } else if title {
                    style.template.color(dark)
                } else if dark {
                    0xe0e6ef
                } else {
                    0x293342
                };
                TextRun {
                    len,
                    font: face,
                    color: rgb(color).into(),
                    background_color: m
                        .code
                        .then(|| rgb(if dark { 0x45546a } else { 0xeaf0f6 }).into()),
                    underline: m.link.then(|| UnderlineStyle {
                        thickness: px(1.),
                        ..Default::default()
                    }),
                    strikethrough: (m.strike > 0).then(|| StrikethroughStyle {
                        thickness: px(1.),
                        color: None,
                    }),
                }
            })
            .collect();
        StyledText::new(self.text.clone()).with_runs(runs)
    }
}

#[derive(Default)]
struct Block {
    line: usize,
    level: u8,
    indent: usize,
    quote: bool,
    code: bool,
    rule: bool,
    table: bool,
    header: bool,
    cells: Vec<Cell>,
}
impl Block {
    fn append(&mut self, s: &str, m: Marks) {
        if self.cells.is_empty() {
            self.cells.push(Cell::default());
        }
        self.cells.last_mut().unwrap().append(s, m);
    }
    fn render(&self, style: &Style, dark: bool, zoom: i32) -> Div {
        let body = style.size as f32 * (96. / 72.) * zoom as f32 / 100.;
        let size = body * scale(self.level) * if self.code { 0.92 } else { 1. };
        let edge = rgb(if dark { 0x536174 } else { 0xd9e1ea });
        let shade = rgb(if dark { 0x252d39 } else { 0xf2f5f9 });
        let accent = rgb(style.template.color(dark));
        let decoration = if matches!(self.level, 1 | 2) {
            style.template.decoration()
        } else {
            Decoration::Plain
        };
        let block = column()
            .flex_shrink_0()
            .w_full()
            .text_size(px(size))
            .line_height(px(size * if self.level > 0 { 1.45 } else { 1.78 }))
            .when(self.level > 0, |v| v.pt(px(body * 0.45)))
            .when(self.quote, |v| v.border_l_3().border_color(edge).pl_3())
            .when(self.indent > 0, |v| {
                v.pl(px(body * self.indent.min(6) as f32))
            })
            .when(self.code, |v| v.bg(shade).rounded_md().px_3().py_2());
        if self.rule {
            return block.child(div().h(px(1.)).bg(edge));
        }
        if self.table {
            return block.child(div().flex().when(self.header, |v| v.bg(shade)).children(
                self.cells.iter().map(|cell| {
                    div()
                        .flex_1()
                        .min_w_0()
                        .border_1()
                        .border_color(edge)
                        .px_2()
                        .py_1()
                        .child(cell.rich(style, self, dark))
                }),
            ));
        }
        block.child(
            div()
                .when(decoration == Decoration::Rule, |v| {
                    v.border_b_1().border_color(accent).pb_1()
                })
                .when(decoration == Decoration::Bar, |v| {
                    v.border_l_3().border_color(accent).pl_2()
                })
                .children(self.cells.iter().map(|c| c.rich(style, self, dark))),
        )
    }
}

#[derive(Default)]
pub struct Flow {
    blocks: Vec<Block>,
}

impl Flow {
    pub fn parse(input: &str) -> Self {
        let mut blocks = Vec::new();
        let mut b = Block::default();
        let mut marks = Marks::default();
        let mut lists = Vec::<Option<u64>>::new();
        let mut quotes = 0usize;
        let lines = input
            .match_indices('\n')
            .map(|(n, _)| n)
            .collect::<Vec<_>>();
        let flush = |b: &mut Block, blocks: &mut Vec<Block>| {
            if !b.cells.is_empty() || b.rule || b.code {
                blocks.push(std::mem::take(b));
            }
        };
        for (event, range) in parser(input).into_offset_iter() {
            let line = lines.partition_point(|&n| n < range.start);
            if b.cells.is_empty() && !b.table && !b.code && b.level == 0 {
                b.line = line;
                b.quote = quotes > 0;
                b.indent = lists.len().saturating_sub(1);
            }
            match event {
                Event::Start(tag) => match tag {
                    Tag::Heading { level, .. } => b.level = level as u8,
                    Tag::BlockQuote(_) => {
                        flush(&mut b, &mut blocks);
                        quotes += 1;
                    }
                    Tag::List(start) => {
                        flush(&mut b, &mut blocks);
                        lists.push(start);
                    }
                    Tag::Item => {
                        let prefix = match lists.last_mut() {
                            Some(Some(n)) => {
                                let label = format!("{n}.  ");
                                *n = n.saturating_add(1);
                                label
                            }
                            _ => "•  ".into(),
                        };
                        b.append(&prefix, marks);
                    }
                    Tag::TableHead | Tag::TableRow => {
                        b.table = true;
                        b.header = matches!(tag, Tag::TableHead);
                    }
                    Tag::TableCell => b.cells.push(Cell::default()),
                    Tag::CodeBlock(_) => b.code = true,
                    Tag::Emphasis => marks.em += 1,
                    Tag::Strong => marks.strong += 1,
                    Tag::Strikethrough => marks.strike += 1,
                    Tag::Link { .. } => marks.link = true,
                    _ => (),
                },
                Event::End(tag) => match tag {
                    TagEnd::List(_) => {
                        lists.pop();
                    }
                    TagEnd::BlockQuote(_) => {
                        flush(&mut b, &mut blocks);
                        quotes = quotes.saturating_sub(1);
                    }
                    TagEnd::Paragraph
                    | TagEnd::Heading(_)
                    | TagEnd::Item
                    | TagEnd::CodeBlock
                    | TagEnd::TableHead
                    | TagEnd::TableRow
                    | TagEnd::HtmlBlock => flush(&mut b, &mut blocks),
                    TagEnd::Strong => marks.strong -= 1,
                    TagEnd::Emphasis => marks.em -= 1,
                    TagEnd::Strikethrough => marks.strike -= 1,
                    TagEnd::Link => marks.link = false,
                    _ => (),
                },
                Event::Text(s) | Event::Html(s) | Event::InlineHtml(s) => b.append(&s, marks),
                Event::Code(s) => b.append(
                    &s,
                    Marks {
                        code: true,
                        ..marks
                    },
                ),
                Event::SoftBreak => b.append(" ", marks),
                Event::HardBreak => b.append("\n", marks),
                Event::TaskListMarker(done) => {
                    b.cells.clear();
                    b.append(if done { "☑  " } else { "☐  " }, marks);
                }
                Event::Rule => {
                    b.rule = true;
                    flush(&mut b, &mut blocks);
                }
                _ => (),
            }
        }
        flush(&mut b, &mut blocks);
        Self { blocks }
    }
    pub fn anchors(&self) -> Vec<Anchor> {
        self.blocks
            .iter()
            .enumerate()
            .map(|(page, b)| Anchor {
                page,
                line: b.line,
                column: 0,
                x: 0.,
                y: 0.,
                file: None,
            })
            .collect()
    }
    pub fn specimen(style: &Style) -> Div {
        let sample=Self::parse("# 湖畔 · Field Notes\n\n晨光落在湖面，远山渐渐清晰。Light across the lake.\n\n## 观测记录 · Observations");
        column()
            .gap_2()
            .debug_selector(|| "specimen-text".into())
            .children(sample.blocks.iter().map(|b| b.render(style, false, 100)))
    }
}
impl Workspace {
    pub fn markdown_flow(&self, paper: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        let style = Style::new(&self.settings, &self.fonts);
        let dark = self.settings.dark();
        paper
            .flex()
            .flex_col()
            .items_center()
            .px(px(24.))
            .py(px(20.))
            .bg(self.surface())
            .children(self.flow.blocks.iter().enumerate().map(|(index, b)| {
                let selected = self.linked.marker.as_ref().is_some_and(|a| a.page == index);
                div()
                    .id(("md-block", index))
                    .debug_selector(move || format!("md-block-{index}").into())
                    .flex_shrink_0()
                    .w_full()
                    .max_w(px(780.))
                    .pb(px(if b.table {
                        0.
                    } else if b.level > 0 {
                        8.
                    } else {
                        12.
                    }))
                    .when(selected, |v| v.bg(self.tint()).rounded_md())
                    .child(b.render(&style, dark, self.zoom))
                    .on_click(cx.listener(move |app, e: &ClickEvent, w, cx| {
                        if e.standard_click() && e.click_count() == 2 {
                            if let Err(err) = app.jump_source(index, e.position(), w, cx) {
                                app.status = err.to_string();
                            }
                            cx.notify();
                        }
                    }))
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::Flow;
    #[test]
    fn mixed_script_blocks() {
        let flow=Flow::parse("# 中文 Title\n\n- [x] **文稿**\n- *Text*\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n~~~\n# <b>raw</b>\n~~~");
        assert_eq!(
            flow.anchors().iter().map(|a| a.line).collect::<Vec<_>>(),
            [0, 2, 3, 5, 7, 9]
        );
        let cells = &flow.blocks[0].cells;
        assert_eq!(cells[0].text, "中文 Title");
        assert_eq!(cells[0].spans[0].0, 6);
        assert!(cells[0].spans[0].2 && !cells[0].spans[1].2);
        assert!(flow.blocks[1].cells[0].text.starts_with('☑'));
        assert!(flow.blocks[3].header);
        assert_eq!(flow.blocks[4].cells.len(), 2);
        assert!(flow.blocks[5].code);
    }
}
