use super::*;
use crate::header::{glyph, Chrome, HEIGHT};
use gpui::prelude::FluentBuilder;
use settings::THEMES;

pub(crate) fn row() -> Div {
    div().flex().items_center().gap_2()
}
pub(crate) fn column() -> Div {
    div().flex().flex_col().min_h_0().min_w_0()
}
pub(crate) fn spacer() -> Div {
    div().flex_1()
}

impl Workspace {
    pub(crate) fn button(
        &self,
        id: impl Into<ElementId>,
        label: &'static str,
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
            .child(self.tr(label))
            .on_click(cx.listener(move |s, _, w, cx| s.handle(cmd, w, cx)))
    }
    pub(crate) fn line(&self) -> Rgba {
        rgb(if self.settings.dark() {
            0x414552
        } else {
            0xd9e2e8
        })
    }
    pub(crate) fn icon(
        &self,
        path: &'static str,
        tip: &'static str,
        cmd: Command,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let accent = self.settings.accent();
        let tip = self.tr(tip);
        let disabled = match cmd {
            Command::Export => self.preview.is_none(),
            Command::Clean => self.busy || self.path.is_none(),
            _ => false,
        };
        let active = match cmd {
            Command::Preferences => self.preferences,
            Command::Math => self.math_open,
            Command::Toggle(p) => self.panels[p as usize],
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
                    .child(self.tr(label)),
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
                self.tr("默认字体").to_owned()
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
                .child(div().w(px(60.)).child(self.tr(label)))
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
                                self.tr("默认字体").to_owned()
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
    pub fn build_state(&self) -> (&'static str, &'static str, Rgba) {
        if self.busy {
            ("icons/loader-circle.svg", "编译中", self.settings.accent())
        } else if self.timer.is_some() {
            ("icons/loader.svg", "等待编译", self.icon_ink())
        } else if !self.issues.is_empty() && self.preview.is_some() {
            ("icons/triangle-alert.svg", "编译警告", rgb(0xcd8122))
        } else if !self.issues.is_empty() {
            ("icons/circle-x.svg", "编译失败", rgb(0xd45153))
        } else if self.preview.is_some() {
            ("icons/circle-check.svg", "编译成功", rgb(0x299863))
        } else {
            ("icons/info.svg", "待编译", self.icon_ink())
        }
    }
    fn build_indicator(&self, cx: &Context<Self>) -> Stateful<Div> {
        let (icon, text, color) = self.build_state();
        let mut label = self.tr(text).to_string();
        if !self.issues.is_empty() && !self.busy {
            label.push_str(&format!(" ({})", self.issues.len()));
        }
        row()
            .id("build-indicator")
            .cursor_pointer()
            .text_color(color)
            .font_weight(FontWeight::SEMIBOLD)
            .child(glyph(icon, 16., color))
            .child(label)
            .on_click(cx.listener(|app, _, w, cx| app.handle(Command::Tab(Tab::Issues), w, cx)))
    }
    fn math_panel(&self, cx: &Context<Self>) -> Div {
        let mut panel = column()
            .px_4()
            .py_2()
            .gap_2()
            .border_b_1()
            .border_color(self.line());
        for (label, indices) in [
            ("常用公式", 0..10),
            ("希腊字母", 10..23),
            ("数学符号", 23..math::ITEMS.len()),
        ] {
            let mut group = row().flex_wrap().gap_1().child(
                div()
                    .text_sm()
                    .text_color(self.settings.accent())
                    .child(self.tr(label)),
            );
            for i in indices {
                group = group.child(self.button(
                    ("formula-item", i),
                    math::ITEMS[i].0,
                    Command::Insert(i),
                    false,
                    cx,
                ));
            }
            panel = panel.child(group);
        }
        panel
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
                    .child(self.tr(name))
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
                    .child(glyph("icons/loader-circle.svg", 18., s.accent()))
                    .child(self.tr("自动编译延迟"))
                    .child(spacer())
                    .child(div().w(px(70.)).child(Input::new(&self.delay_input)))
                    .child(self.tr("秒"))
                    .child(self.button("delay", "应用", Command::Delay, true, cx)),
            )
            .child(div().text_xs().opacity(0.8).child(format!(
                "{} · {} s  /  1–3600 s",
                self.tr("当前延迟"),
                s.delay
            )));
        if self.distributions.is_empty() {
            tex = tex.child(self.tr("未检测到 LaTeX 发行版"));
        }
        for (root, bin, engines) in &self.distributions {
            let mut tags = row().flex_wrap();
            for name in engines {
                tags = tags.child(
                    div()
                        .text_xs()
                        .rounded_full()
                        .px_2()
                        .py_1()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(s.accent())
                        .bg(Rgba {
                            a: 0.13,
                            ..s.accent()
                        })
                        .child(*name),
                );
            }
            let title = if root.to_string_lossy().to_lowercase().contains("texlive") {
                format!(
                    "TeX Live  {}",
                    root.file_name().unwrap_or_default().to_string_lossy()
                )
            } else if root.to_string_lossy().to_lowercase().contains("miktex") {
                "MiKTeX".to_string()
            } else {
                "TeX".to_string()
            };
            let mut info = column()
                .p_3()
                .rounded_lg()
                .gap_2()
                .border_1()
                .border_color(self.line())
                .bg(rgb(if s.dark() { 0x22232c } else { 0xffffff }))
                .child(
                    row()
                        .child(glyph("icons/circle-check.svg", 18., rgb(0x439c66)))
                        .child(div().font_weight(FontWeight::BOLD).child(title)),
                )
                .child(tags);
            for (label, path) in [("安装路径", root), ("程序路径", bin)] {
                let value = path.display().to_string();
                info = info.child(
                    row()
                        .child(glyph("icons/folder.svg", 15., self.icon_ink()))
                        .child(div().text_xs().child(self.tr(label)))
                        .child(
                            div()
                                .flex_1()
                                .id(SharedString::from(format!("{label}{value}")))
                                .truncate()
                                .text_xs()
                                .cursor_pointer()
                                .child(value.clone())
                                .on_click(move |_, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(value.clone()))
                                }),
                        ),
                );
            }
            tex = tex.child(info);
        }
        let cli = s.typst_cli.is_some();
        let typst = self
            .card("Typst")
            .child(
                row()
                    .flex_wrap()
                    .child(self.button("builtin", "内置", Command::Typst(false), !cli, cx))
                    .child(self.button("system", "系统", Command::Typst(true), cli, cx))
                    .child(spacer())
                    .child(self.button("browse", "选择程序", Command::BrowseTypst, false, cx)),
            )
            .child(div().text_sm().child(if self.typst_version.is_empty() {
                self.tr("未检测到系统 Typst").to_string()
            } else {
                self.typst_version.clone()
            }))
            .child(
                div().text_xs().child(
                    self.typst_path
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default(),
                ),
            );
        let content = column()
            .gap_3()
            .p_4()
            .child(
                self.card("界面语言").child(
                    row()
                        .child(self.button(
                            "zh",
                            "简体中文",
                            Command::Language(false),
                            !s.english,
                            cx,
                        ))
                        .child(self.button(
                            "en",
                            "English",
                            Command::Language(true),
                            s.english,
                            cx,
                        )),
                ),
            )
            .child(self.card("主题颜色").child(colors))
            .child(
                self.card("界面与编辑器")
                    .child(self.font_row(Family::Ui, cx))
                    .child(self.font_row(Family::Editor, cx))
                    .child(
                        row()
                            .flex_wrap()
                            .child(self.button(
                                "lines",
                                "显示行号",
                                Command::Lines,
                                s.line_numbers,
                                cx,
                            ))
                            .child(self.button(
                                "sync",
                                "同步滚动",
                                Command::LinkedScroll,
                                s.linked_scroll,
                                cx,
                            ))
                            .child(self.button("wrap", "自动换行", Command::Wrap, s.wrap, cx))
                            .child(self.button(
                                "guides",
                                "缩进参考线",
                                Command::Guides,
                                s.guides,
                                cx,
                            )),
                    )
                    .child(
                        row()
                            .child(self.tr("Tab 空格数"))
                            .child(spacer())
                            .child(self.button("less-spaces", "−", Command::Spaces(-1), false, cx))
                            .child(s.spaces.to_string())
                            .child(self.button("more-spaces", "+", Command::Spaces(1), false, cx)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .child(self.tr("自动换行仅影响显示，保留原文件的换行。")),
                    ),
            )
            .child(
                self.card("Markdown 排版 · A4")
                    .child(self.font_row(Family::Markdown, cx)),
            )
            .child(typst)
            .child(tex);
        column()
            .size_full()
            .child(
                row()
                    .px_4()
                    .h(px(48.))
                    .child(div().font_weight(FontWeight::BOLD).child(self.tr("设置")))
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
            .child(div().w(px(1.)).h(px(20.)).bg(rgb(line)))
            .child(self.icon("formula", "公式与符号", Command::Math, cx))
            .child(self.icon("icons/replace.svg", "查找与替换", Command::Find, cx))
            .child(self.header_space(chrome, cx))
            .child(
                row()
                    .gap_1()
                    .rounded_lg()
                    .bg(rgb(base))
                    .child(self.icon(
                        "icons/panel-left.svg",
                        "侧栏",
                        Command::Toggle(Panel::Sidebar),
                        cx,
                    ))
                    .child(self.icon("editor", "编辑器", Command::Toggle(Panel::Editor), cx))
                    .child(self.icon(
                        "icons/panel-right.svg",
                        self.tr("预览"),
                        Command::Toggle(Panel::Preview),
                        cx,
                    )),
            )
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
                b.child(
                    div()
                        .text_sm()
                        .text_color(rgb(muted))
                        .child(self.tr("实时预览")),
                )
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
            .debug_selector(|| "source-pane".into())
            .flex_1()
            .h_full()
            .bg(rgb(card))
            .border_r_1()
            .border_color(rgb(line))
            .child(div().flex_1().min_h_0().p_3().child(editor));
        let count = self.images.len();
        let controls = row()
            .gap_1()
            .text_sm()
            .px_2()
            .h(px(44.))
            .bg(rgb(card))
            .border_b_1()
            .border_color(rgb(line))
            .child(if self.format == Format::Markdown {
                self.tr("预览 · A4")
            } else {
                self.tr("预览")
            })
            .child(spacer())
            .child(self.icon("icons/chevron-left.svg", "上一页", Command::Page(-1), cx))
            .child(format!("{} / {count}", (self.page + 1).min(count)))
            .child(self.icon("icons/chevron-right.svg", "下一页", Command::Page(1), cx))
            .child(button("minus", "−", Command::Zoom(-10), false))
            .child(format!("{}%", self.zoom))
            .child(button("plus", "+", Command::Zoom(10), false));
        let mut paper = div()
            .id(("paper", self.id))
            .track_scroll(&self.paper_scroll)
            .debug_selector(|| "paper-scroll".into())
            .flex_1()
            .min_h_0()
            .overflow_scroll()
            .px_4()
            .pb_4();
        let width = self.page_width(w);
        if !self.images.is_empty() {
            paper = paper.flex().flex_col().gap(px(scroll::GAP));
            for (index, (image, aspect)) in self.images.iter().enumerate() {
                let height = width * aspect;
                paper = paper.child(
                    div()
                        .flex_shrink_0()
                        .when(index == 0, |v| v.debug_selector(|| "page-box".into()))
                        .w(px(width))
                        .h(px(height))
                        .bg(rgb(0xffffff))
                        .child(
                            img(image.clone())
                                .when(index == 0, |v| v.debug_selector(|| "page-image".into()))
                                .w(px(width))
                                .h(px(height)),
                        ),
                );
            }
        } else {
            paper = paper.child(div().p_5().text_color(rgb(muted)).child(self.status_text()));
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
            .on_action(cx.listener(|s, _: &NextDocument, w, cx| s.cycle(1, w, cx)))
            .on_action(cx.listener(|s, _: &PreviousDocument, w, cx| s.cycle(-1, w, cx)))
            .on_action(
                cx.listener(|s, _: &CloseDocument, w, cx| s.handle(Command::CloseDoc(s.id), w, cx)),
            )
            .on_action(cx.listener(|s, _: &Open, w, cx| s.handle(Command::Open, w, cx)))
            .on_action(cx.listener(|s, _: &Save, w, cx| s.handle(Command::Save(false), w, cx)))
            .on_action(cx.listener(|s, _: &SaveAs, w, cx| s.handle(Command::Save(true), w, cx)))
            .on_action(cx.listener(|s, _: &Build, w, cx| s.handle(Command::Build, w, cx)))
            .on_action(
                cx.listener(|s, _: &Preferences, w, cx| s.handle(Command::Preferences, w, cx)),
            )
            .child(toolbar)
            .child(self.name_bar(cx).bg(rgb(card)))
            .when(self.new_menu, |v| v.child(bar))
            .when(self.math_open, |v| v.child(self.math_panel(cx)))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .when(self.panels[0] && !self.preferences, |v| {
                        v.child(self.sidebar(cx))
                    })
                    .when(self.panels[1], |v| v.child(source))
                    .when(self.panels[2] || self.preferences, |v| v.child(preview))
                    .child(self.scroll_probe(width, cx)),
            )
            .child(
                row()
                    .px_4()
                    .h(px(32.))
                    .bg(rgb(card))
                    .border_t_1()
                    .border_color(rgb(line))
                    .text_color(rgb(muted))
                    .text_sm()
                    .flex_shrink_0()
                    .child(self.build_indicator(cx))
                    .child(div().flex_1().truncate().child(self.status_text()))
                    .child({
                        let pos = self.editor.read(cx).cursor_position();
                        format!(
                            "{} {}  ·  {} {}",
                            self.tr("行"),
                            pos.line + 1,
                            self.tr("列"),
                            pos.character + 1
                        )
                    })
                    .child(format!(
                        "{} {}   ·   UTF-8",
                        self.editor.read(cx).value().chars().count(),
                        self.tr("字符")
                    )),
            )
    }
}
