use super::*;
use crate::header::{glyph, Chrome, HEIGHT};
use gpui::prelude::FluentBuilder;
use settings::THEMES;

fn row() -> Div {
    div().flex().items_center().gap_2()
}
fn column() -> Div {
    div().flex().flex_col().min_h_0().min_w_0()
}
fn spacer() -> Div {
    div().flex_1()
}

impl Workspace {
    fn button(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        cmd: Command,
        active: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let accent = self.settings.accent();
        row()
            .id(id)
            .px_2()
            .py_1()
            .rounded(px(7.))
            .border_1()
            .border_color(self.line())
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .whitespace_nowrap()
            .when(active, |b| {
                b.bg(accent).text_color(rgb(if self.settings.dark() {
                    0x102e30
                } else {
                    0xffffff
                }))
            })
            .hover(move |b| b.bg(Rgba { a: 0.18, ..accent }).text_color(accent))
            .child(label.into())
            .on_click(cx.listener(move |s, _, w, cx| s.handle(cmd, w, cx)))
    }
    fn line(&self) -> Rgba {
        rgb(if self.settings.dark() {
            0x414552
        } else {
            0xd9e2e8
        })
    }
    fn icon(
        &self,
        path: &'static str,
        tip: &'static str,
        cmd: Command,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let accent = self.settings.accent();
        let disabled = match cmd {
            Command::Export => self.preview.is_none(),
            Command::Clean => self.busy || self.path.is_none(),
            _ => false,
        };
        let active = match cmd {
            Command::Preferences => self.preferences,
            Command::NewMenu => self.new_menu,
            Command::Build => true,
            _ => false,
        };
        row()
            .id(path)
            .size(px(34.))
            .flex_shrink_0()
            .group("tool-icon")
            .rounded(px(9.))
            .justify_center()
            .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(tip).build(w, cx))
            .when(active, |b| {
                b.bg(Rgba { a: 0.14, ..accent }).text_color(accent)
            })
            .when(disabled, |b| b.opacity(0.36))
            .when(!disabled, |b| {
                b.cursor_pointer()
                    .hover(move |b| b.bg(Rgba { a: 0.20, ..accent }).text_color(accent))
                    .active(move |b| b.bg(Rgba { a: 0.28, ..accent }))
                    .on_click(cx.listener(move |s, _, w, cx| s.handle(cmd, w, cx)))
            })
            .child(
                glyph(path, 20., if active { accent } else { self.icon_ink() })
                    .when(!disabled, |icon| {
                        icon.group_hover("tool-icon", move |s| s.text_color(accent))
                    }),
            )
    }
    fn card(&self, label: &'static str) -> Div {
        let color = rgb(if self.settings.dark() {
            0x22232c
        } else {
            0xffffff
        });
        column()
            .flex_shrink_0()
            .p(px(14.))
            .gap(px(10.))
            .rounded(px(12.))
            .border_1()
            .border_color(self.line())
            .bg(color.blend(Rgba {
                a: 0.045,
                ..self.settings.accent()
            }))
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .text_color(self.settings.accent())
                    .child(label),
            )
    }
    fn font_row(&self, f: Family, cx: &Context<Self>) -> Div {
        let s = &self.settings;
        let (label, font, size, unit) = match f {
            Family::Ui => ("界面", &s.ui, s.ui_size, "px"),
            Family::Editor => ("编辑器", &s.editor, s.editor_size, "px"),
            Family::Markdown => ("正文", &s.markdown, s.markdown_size, "pt"),
        };
        let id = f as usize;
        let open = self.font_list == Some(f);
        let dropdown = row()
            .id(("family", id))
            .flex_1()
            .min_w_0()
            .justify_between()
            .px_3()
            .py_1()
            .border_1()
            .rounded(px(9.))
            .border_color(if open { s.accent() } else { self.line() })
            .bg(rgb(if s.dark() { 0x22232c } else { 0xffffff }))
            .cursor_pointer()
            .on_click(cx.listener(move |app, _, w, cx| app.handle(Command::FontList(f), w, cx)))
            .child(div().flex_1().truncate().child(if font.is_empty() {
                "默认字体".to_owned()
            } else {
                font.clone()
            }))
            .child(glyph(
                if open {
                    "icons/chevron-up.svg"
                } else {
                    "icons/chevron-down.svg"
                },
                16.,
                self.icon_ink(),
            ));
        let mut block = column().flex_shrink_0().gap_1().child(
            row()
                .child(div().w(px(60.)).child(label))
                .child(dropdown)
                .child(self.button(("smaller", id), "−", Command::Size(f, -1), false, cx))
                .child(format!("{size} {unit}"))
                .child(self.button(("larger", id), "+", Command::Size(f, 1), false, cx)),
        );
        if open {
            let mut list = div()
                .id(("fonts", id))
                .h(px(186.))
                .overflow_y_scroll()
                .bg(rgb(if s.dark() { 0x22232c } else { 0xffffff }))
                .border_1()
                .border_color(self.line())
                .rounded(px(9.))
                .p_1();
            for (i, name) in self.fonts.iter().enumerate() {
                let accent = s.accent();
                list =
                    list.child(
                        row()
                            .id(("font", i))
                            .cursor_pointer()
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .when(font == name, |v| {
                                v.text_color(accent).font_weight(FontWeight::BOLD)
                            })
                            .hover(move |v| v.bg(Rgba { a: 0.12, ..accent }))
                            .child(if i == 0 {
                                "默认字体".to_owned()
                            } else {
                                name.clone()
                            })
                            .on_click(cx.listener(move |app, _, w, cx| {
                                app.handle(Command::Font(f, i), w, cx)
                            })),
                    );
            }
            block = block.child(list);
        }
        block
    }
    fn settings_panel(&self, cx: &Context<Self>) -> Div {
        let s = &self.settings;
        let mut colors = row().flex_wrap();
        for (i, &(name, color)) in THEMES.iter().enumerate() {
            colors = colors.child(
                row()
                    .id(("theme", i))
                    .px_2()
                    .py_1()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(if i == s.theme { s.accent() } else { rgba(0) })
                    .cursor_pointer()
                    .child(div().size_4().rounded_full().bg(rgb(color)))
                    .child(name)
                    .on_click(
                        cx.listener(move |app, _, w, cx| app.handle(Command::Theme(i), w, cx)),
                    ),
            );
        }
        let mut tex = self
            .card("LaTeX 发行版")
            .child(
                row()
                    .flex_wrap()
                    .child("停笔后")
                    .child(div().w(px(74.)).child(Input::new(&self.delay_input)))
                    .child("秒自动编译")
                    .child(self.button("delay", "应用", Command::Delay, false, cx)),
            )
            .child(
                div()
                    .text_sm()
                    .child(format!("当前延迟 {} 秒 · 可设 1–3600 秒", s.delay)),
            );
        if self.distributions.is_empty() {
            tex = tex.child("未检测到 LaTeX 发行版");
        }
        for (root, bin, engines) in &self.distributions {
            tex = tex.child(
                div()
                    .text_sm()
                    .child(format!("安装路径  {}", root.display())),
            );
            if root != bin {
                tex = tex.child(
                    div()
                        .text_sm()
                        .child(format!("程序路径  {}", bin.display())),
                );
            }
            tex = tex.child(div().text_sm().child(engines.join("  ·  ")));
        }
        let content = column()
            .gap_3()
            .p_4()
            .child(self.card("主题颜色").child(colors))
            .child(
                self.card("界面与编辑器")
                    .child(self.font_row(Family::Ui, cx))
                    .child(self.font_row(Family::Editor, cx)),
            )
            .child(
                self.card("Markdown 排版 · A4")
                    .child(self.font_row(Family::Markdown, cx)),
            )
            .child(tex);
        column()
            .size_full()
            .child(
                row()
                    .px_4()
                    .h(px(48.))
                    .child(div().font_weight(FontWeight::BOLD).child("设置"))
                    .child(spacer())
                    .child(self.button("done", "完成", Command::Preferences, true, cx)),
            )
            .child(
                div()
                    .id("settings-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(content),
            )
    }
}
impl Render for Workspace {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = &self.settings;
        let (base, card, line, ink, muted) = if s.dark() {
            (0x191b24, 0x22232c, 0x373945, 0xeff3f8, 0xa5afbf)
        } else {
            (0xeff3f6, 0xffffff, 0xdce4eb, 0x213040, 0x617386)
        };
        let name = self
            .path
            .as_deref()
            .and_then(Path::file_name)
            .and_then(|n| n.to_str())
            .unwrap_or("未命名");
        let title = format!("{}{}", name, if self.dirty(cx) { "  •" } else { "" });
        let button = |id, label, cmd, active| self.button(id, label, cmd, active, cx);
        let chrome = Chrome::current(w);
        #[cfg(test)]
        let chrome = self.test_chrome.unwrap_or(chrome);
        let toolbar = row()
            .debug_selector(|| "header".into())
            .flex_shrink_0()
            .h(px(HEIGHT))
            .pl(px(12.))
            .pr(px(if chrome == Chrome::Windows { 0. } else { 12. }))
            .bg(rgb(card))
            .border_b_1()
            .border_color(rgb(line))
            .child(self.icon("icons/plus.svg", "新建文稿", Command::NewMenu, cx))
            .child(self.icon(
                "icons/folder-open.svg",
                if cfg!(target_os = "macos") {
                    "打开  ⌘O"
                } else {
                    "打开  Ctrl+O"
                },
                Command::Open,
                cx,
            ))
            .child(self.icon(
                "save",
                if cfg!(target_os = "macos") {
                    "保存  ⌘S"
                } else {
                    "保存  Ctrl+S"
                },
                Command::Save(false),
                cx,
            ))
            .child(self.icon(
                "save-as",
                if cfg!(target_os = "macos") {
                    "另存为  ⇧⌘S"
                } else {
                    "另存为  Ctrl+Shift+S"
                },
                Command::Save(true),
                cx,
            ))
            .child(self.header_space(chrome, cx))
            .when(self.format == Format::Latex, |b| {
                b.child(
                    row()
                        .gap_1()
                        .p_1()
                        .rounded(px(10.))
                        .bg(rgb(base))
                        .child(button(
                            "manual",
                            "手动",
                            Command::Mode(false),
                            !s.latex_auto,
                        ))
                        .child(button("auto", "自动", Command::Mode(true), s.latex_auto)),
                )
                .child(self.icon(
                    "clean",
                    "清理当前文稿的 build 编译文件",
                    Command::Clean,
                    cx,
                ))
            })
            .when(self.format != Format::Latex, |b| {
                b.child(div().text_sm().text_color(rgb(muted)).child("实时预览"))
            })
            .child(self.icon(
                if self.busy {
                    "icons/loader-circle.svg"
                } else {
                    "run"
                },
                if cfg!(target_os = "macos") {
                    "立即编译  ⌘Enter"
                } else {
                    "立即编译  Ctrl+Enter"
                },
                Command::Build,
                cx,
            ))
            .child(self.icon("export", "导出 PDF", Command::Export, cx))
            .child(div().w(px(1.)).h(px(20.)).bg(rgb(line)))
            .child(self.icon(
                "icons/settings.svg",
                if cfg!(target_os = "macos") {
                    "设置  ⌘,"
                } else {
                    "设置  Ctrl+,"
                },
                Command::Preferences,
                cx,
            ))
            .when(chrome != Chrome::Native, |bar| {
                bar.child(self.window_buttons(chrome, w.is_maximized(), cx))
            });
        let mut bar = row().px_4().py_2().bg(rgb(card));
        for f in [Format::Markdown, Format::Typst, Format::Latex] {
            bar = bar.child(button(f.info().1, f.info().0, Command::New(f), false));
        }
        let editor = Input::new(&self.editor)
            .appearance(false)
            .bordered(false)
            .h_full()
            .text_size(px(s.editor_size as f32))
            .font_family(if s.editor.is_empty() {
                gpui_component::Theme::global(cx).mono_font_family.clone()
            } else {
                s.editor.clone().into()
            });
        let source = column()
            .flex_1()
            .h_full()
            .bg(rgb(card))
            .border_r_1()
            .border_color(rgb(line))
            .child(
                row()
                    .px_4()
                    .h(px(44.))
                    .border_b_1()
                    .border_color(rgb(line))
                    .child(
                        div()
                            .text_color(s.accent())
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.format.info().0),
                    )
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .text_color(rgb(muted))
                            .child(title),
                    ),
            )
            .child(div().flex_1().min_h_0().p_3().child(editor));
        let count = self.preview.as_ref().map_or(0, |o| o.pages.len());
        let controls = row()
            .px_3()
            .h(px(44.))
            .bg(rgb(card))
            .border_b_1()
            .border_color(rgb(line))
            .child(if self.format == Format::Markdown {
                "预览 · A4"
            } else {
                "预览"
            })
            .child(spacer())
            .child(self.icon("icons/chevron-left.svg", "上一页", Command::Page(-1), cx))
            .child(format!("{} / {count}", (self.page + 1).min(count)))
            .child(self.icon("icons/chevron-right.svg", "下一页", Command::Page(1), cx))
            .child(button("minus", "−", Command::Zoom(-10), false))
            .child(format!("{}%", self.zoom))
            .child(button("plus", "+", Command::Zoom(10), false));
        let mut paper = div()
            .id("paper")
            .track_scroll(&self.paper_scroll)
            .debug_selector(|| "paper-scroll".into())
            .flex_1()
            .min_h_0()
            .overflow_scroll()
            .px_4()
            .pb_4();
        if let Some(image) = &self.image {
            let width = (f32::from(w.viewport_size().width) * 0.5 - 36.) * self.zoom as f32 / 100.;
            paper = paper.child(
                div()
                    .debug_selector(|| "page-box".into())
                    .w(px(width))
                    .h(px(width * self.aspect))
                    .bg(rgb(0xffffff))
                    .child(
                        img(image.clone())
                            .debug_selector(|| "page-image".into())
                            .w(px(width))
                            .h(px(width * self.aspect)),
                    ),
            );
        } else {
            paper = paper.child(
                div()
                    .p_5()
                    .text_color(rgb(muted))
                    .child(self.status.clone()),
            );
        }
        let preview = column().flex_1().h_full().when_else(
            self.preferences,
            |v| v.bg(rgb(card)).child(self.settings_panel(cx)),
            |v| v.child(controls).child(paper),
        );
        column()
            .size_full()
            .bg(rgb(base))
            .text_color(rgb(ink))
            .text_size(px(s.ui_size as f32))
            .when(!s.ui.is_empty(), |v| v.font_family(s.ui.clone()))
            .on_action(cx.listener(|s, _: &Open, w, cx| s.handle(Command::Open, w, cx)))
            .on_action(cx.listener(|s, _: &Save, w, cx| s.handle(Command::Save(false), w, cx)))
            .on_action(cx.listener(|s, _: &SaveAs, w, cx| s.handle(Command::Save(true), w, cx)))
            .on_action(cx.listener(|s, _: &Build, w, cx| s.handle(Command::Build, w, cx)))
            .on_action(
                cx.listener(|s, _: &Preferences, w, cx| s.handle(Command::Preferences, w, cx)),
            )
            .child(toolbar)
            .when(self.new_menu, |v| v.child(bar))
            .child(div().flex().flex_1().min_h_0().child(source).child(preview))
            .child(
                row()
                    .px_4()
                    .h(px(32.))
                    .bg(rgb(card))
                    .border_t_1()
                    .border_color(rgb(line))
                    .text_color(rgb(muted))
                    .text_sm()
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .child(self.status.lines().next().unwrap_or_default().to_owned()),
                    )
                    .child(format!(
                        "{} 字符   ·   UTF-8",
                        self.editor.read(cx).value().chars().count()
                    )),
            )
    }
}
