//! Built-ins open as unsaved text. Publisher templates use a separate project gallery.
mod archive;
pub mod publishers;
use super::*;
use crate::{
    header::glyph,
    view::{column, row, spacer},
};
use gpui::prelude::FluentBuilder;

struct Template {
    title: [&'static str; 2],
    detail: [&'static str; 2],
    icon: &'static str,
    latex: &'static str,
    typst: Option<&'static str>,
}

const ALL: &[Template] = &[
    Template {
        title: ["空白文稿", "Blank"],
        detail: ["基础结构", "Minimal setup"],
        icon: "tabler/file",
        latex: include_str!("../templates/blank.tex"),
        typst: Some(include_str!("../templates/blank.typ")),
    },
    Template {
        title: ["入门示例", "Example"],
        detail: ["湖泊观测与公式", "Lake observations"],
        icon: "tabler/bulb",
        latex: include_str!("../examples/paper.tex"),
        typst: Some(include_str!("../examples/paper.typ")),
    },
    Template {
        title: ["学术论文", "Article"],
        detail: ["摘要与公式引用", "Abstract and equations"],
        icon: "tabler/article",
        latex: include_str!("../templates/article.tex"),
        typst: Some(include_str!("../templates/article.typ")),
    },
    Template {
        title: ["实验报告", "Lab report"],
        detail: ["步骤与数据表格", "Methods and data"],
        icon: "tabler/flask",
        latex: include_str!("../templates/report.tex"),
        typst: Some(include_str!("../templates/report.typ")),
    },
    Template {
        title: ["演示文稿", "Slides"],
        detail: ["16∶9 · 三页", "16∶9 · Three slides"],
        icon: "tabler/presentation",
        latex: include_str!("../templates/slides.tex"),
        typst: Some(include_str!("../templates/slides.typ")),
    },
    Template {
        title: ["个人简历", "Résumé"],
        detail: ["教育与项目经历", "Education and work"],
        icon: "tabler/id",
        latex: include_str!("../templates/cv.tex"),
        typst: Some(include_str!("../templates/cv.typ")),
    },
    Template {
        title: ["中文通用文稿", "Chinese article"],
        detail: ["小四号 · 首行缩进", "Indented paragraphs"],
        icon: "tabler/language",
        latex: include_str!("../templates/chinese.tex"),
        typst: None,
    },
    Template {
        title: ["中文学位论文", "Chinese thesis"],
        detail: ["封面与双语摘要", "Bilingual abstract"],
        icon: "tabler/school",
        latex: include_str!("../templates/thesis.tex"),
        typst: None,
    },
    Template {
        title: ["中文书籍", "Chinese book"],
        detail: ["A5 · 双面章节", "A5 · Two-sided"],
        icon: "tabler/book",
        latex: include_str!("../templates/book.tex"),
        typst: None,
    },
];

pub fn source(format: Format, index: usize, fonts: &[String]) -> String {
    let template = &ALL[index];
    if format == Format::Latex {
        return template.latex.into();
    }
    let text = template.typst.expect("Typst gallery entry");
    let family = [
        "Noto Serif CJK SC",
        "Songti SC",
        "Noto Sans CJK SC",
        "Microsoft YaHei",
        "PingFang SC",
        "SimSun",
        "Source Han Serif SC",
    ]
    .into_iter()
    .find(|name| fonts.iter().any(|f| f.eq_ignore_ascii_case(name)));
    let declaration = match family {
        Some(font) => format!(r#"#set text(lang: "zh", font: ("Libertinus Serif", "{font}"))"#),
        None => r#"#set text(lang: "zh")"#.into(),
    };
    // Avoid warning about platform-specific fallback fonts that are absent here.
    text.lines()
        .map(|s| {
            if s.starts_with("#set text(lang: ") {
                declaration.as_str()
            } else {
                s
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

impl Workspace {
    pub fn new_document_menu(&self, menu: Div, cx: &Context<Self>) -> Div {
        let selection = self.nav.templates;
        let tint = self.tint();
        let hover = self.hover_fill();
        let accent = self.settings.header_accent();
        let lang = self.settings.english as usize;
        let mut formats = column().w(px(176.)).flex_shrink_0().gap_1();
        for f in [Format::Markdown, Format::Typst, Format::Latex] {
            let markdown = f == Format::Markdown;
            formats = formats.child(
                row()
                    .id(f.info().1)
                    .debug_selector(move || format!("new-{}", f.info().1).into())
                    .rounded(px(6.))
                    .px_2()
                    .h(px(38.))
                    .gap_2()
                    .cursor_pointer()
                    .when_else(
                        Some(f) == selection,
                        |v| {
                            v.bg(tint)
                                .text_color(accent)
                                .font_weight(FontWeight::SEMIBOLD)
                        },
                        |v| v.hover(move |v| v.bg(hover)),
                    )
                    .child(f.badge())
                    .child(f.info().0)
                    .child(spacer())
                    .when(!markdown, |v| {
                        v.child(glyph("tabler/chevron-right", 14., self.muted_ink()))
                    })
                    .on_click(cx.listener(move |app, _, w, cx| {
                        app.handle(
                            if markdown {
                                Command::New(f)
                            } else {
                                Command::Templates(f)
                            },
                            w,
                            cx,
                        )
                    })),
            );
        }
        if selection == Some(Format::Latex) {
            formats = formats.child(
                row()
                    .id("publisher-gallery")
                    .debug_selector(|| "publisher-gallery".into())
                    .h(px(36.))
                    .px_2()
                    .rounded_md()
                    .text_sm()
                    .cursor_pointer()
                    .when(self.nav.publishers.is_some(), |v| {
                        v.bg(tint).text_color(accent)
                    })
                    .hover(move |v| v.bg(hover))
                    .child(glyph("tabler/book", 16., accent))
                    .child(self.tr("出版商模板"))
                    .child(spacer())
                    .child(glyph("tabler/chevron-right", 14., self.muted_ink()))
                    .on_click(cx.listener(|app, _, _, cx| {
                        app.nav.publishers = if app.nav.publishers.is_some() {
                            None
                        } else {
                            Some(Default::default())
                        };
                        cx.notify();
                    })),
            );
        }
        let layout = menu
            .flex_row()
            .p_2()
            .gap_3()
            .text_size(px(14.))
            .w(px(if selection.is_some() { 760. } else { 194. }))
            .child(formats);
        let Some(format) = selection else {
            return layout;
        };
        let mut gallery = column()
            .flex_1()
            .gap_2()
            .py_1()
            .px_2()
            .border_l_1()
            .border_color(self.line());
        if let Some(g) = &self.nav.publishers {
            return layout.child(self.publisher_panel(gallery, g, cx));
        }
        for (i, group) in ALL.chunks(3).enumerate() {
            if format == Format::Typst && group[0].typst.is_none() {
                continue;
            }
            if i == 0 || i == 2 {
                let heading = if i == 0 {
                    ["常用模板", "Templates"]
                } else {
                    ["中文写作 · XeLaTeX", "Chinese writing · XeLaTeX"]
                };
                gallery = gallery.child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(self.muted_ink())
                        .child(heading[lang]),
                );
            }
            let mut cards = row().gap_2();
            for (j, t) in group.iter().enumerate() {
                let index = i * 3 + j;
                cards = cards.child(
                    column()
                        .id(("template", index))
                        .debug_selector(move || format!("template-{index}").into())
                        .flex_1()
                        .h(px(84.))
                        .justify_center()
                        .gap(px(3.))
                        .px_3()
                        .rounded(px(10.))
                        .border_1()
                        .border_color(self.line())
                        .bg(self.well())
                        .cursor_pointer()
                        .hover(move |v| v.bg(hover).border_color(accent))
                        .child(glyph(t.icon, 20., accent))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(t.title[lang]))
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(self.muted_ink())
                                .child(t.detail[lang]),
                        )
                        .on_click(cx.listener(move |app, _, w, cx| {
                            app.handle(Command::FromTemplate(format, index), w, cx)
                        })),
                );
            }
            gallery = gallery.child(cards);
        }
        layout.child(gallery)
    }
}

#[cfg(test)]
mod tests {
    use super::{source, ALL};
    use crate::{engine, Command, Format, Root, Workspace};
    use gpui::{px, size, AppContext, TestAppContext};

    #[test]
    fn builtin_templates() {
        for (i, t) in ALL.iter().enumerate().filter(|(_, t)| t.typst.is_some()) {
            let src = source(Format::Typst, i, &[]);
            let out = engine::compile(Format::Typst, src, None, None)
                .unwrap_or_else(|e| panic!("{} {e:#}", t.title[1]));
            assert!(out.pdf.starts_with(b"%PDF"));
            assert_eq!(
                out.pages.len(),
                if i == 4 { 3 } else { 1 },
                "{}",
                t.title[1]
            );
            if i == 4 {
                assert!((engine::aspect(&out.pages[0]) - 9. / 16.).abs() < 0.005);
            }
        }
    }

    #[test]
    #[ignore = "requires XeLaTeX, ctex, Chinese fonts, and Poppler"]
    fn chinese_template_pdfs() {
        let temp = tempfile::tempdir().unwrap();
        let pdf = temp.path().join("template.pdf");
        for (i, example) in [
            "",
            "湖泊观测",
            "研究",
            "实验报告",
            "观测设计",
            "教育经历",
            "中文文稿",
            "学位论文",
            "湖畔手记",
        ]
        .iter()
        .enumerate()
        {
            for format in [Format::Latex, Format::Typst] {
                if format == Format::Typst && ALL[i].typst.is_none() {
                    continue;
                }
                let src = source(format, i, &[]);
                let out = engine::compile(format, src, None, None)
                    .unwrap_or_else(|e| panic!("{format:?} {i} {e:#}"));
                assert!(!out.pages.is_empty());
                if i == 4 {
                    assert_eq!(out.pages.len(), 3);
                }
                std::fs::write(&pdf, out.pdf).unwrap();
                let text = std::process::Command::new(engine::find("pdftotext").unwrap())
                    .arg(&pdf)
                    .arg("-")
                    .output()
                    .unwrap();
                assert!(text.status.success());
                let compact = String::from_utf8(text.stdout)
                    .unwrap()
                    .split_whitespace()
                    .collect::<String>();
                assert!(compact.contains(example), "{format:?} {i}: {compact}");
            }
        }
    }

    #[gpui::test]
    fn gallery_and_engine_picker(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        cx.simulate_resize(size(px(940.), px(580.)));
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.settings.latex_auto = false;
                app.settings.typst_cli = None;
                app.handle(Command::NewMenu, w, cx);
            })
        });
        cx.run_until_parked();
        for id in ["new-tex", "template-7", "engine-choice"] {
            let button = cx.debug_bounds(id).unwrap();
            assert!(button.bottom() < px(580.) && button.right() < px(940.));
            cx.simulate_click(button.center(), Default::default());
        }
        cx.update(|_, cx| {
            let app = view.read(cx);
            assert_eq!(app.format, Format::Latex);
            assert!(app.editor.read(cx).value().contains("学位论文"));
            assert!(app.nav.engines.is_some());
        });
        if let Some(engine) = engine::installed().last().copied() {
            let position = cx.debug_bounds(engine).unwrap().center();
            cx.simulate_click(position, Default::default());
            cx.update(|_, cx| {
                let app = view.read(cx);
                assert_eq!(app.latex_engine, Some(engine));
                assert!(!app.busy && !app.popup_open());
                assert!(!app.dirty(cx));
            });
        } else {
            cx.simulate_keystrokes("escape");
        }
        cx.update(|w, cx| view.update(cx, |app, cx| app.handle(Command::NewMenu, w, cx)));
        cx.run_until_parked();
        for id in ["new-typ", "template-4"] {
            let position = cx.debug_bounds(id).unwrap().center();
            cx.simulate_click(position, Default::default());
        }
        cx.run_until_parked();
        cx.update(|_, cx| {
            let app = view.read(cx);
            assert_eq!(app.format, Format::Typst);
            assert_eq!(app.images.len(), 3, "{}", app.status);
            assert_eq!(app.latex_engine, None);
            assert_eq!(
                app.others[0].latex_engine,
                engine::installed().last().copied()
            );
        });
    }
}
