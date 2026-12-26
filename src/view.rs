use super::*;
use crate::header::{glyph, Chrome, HEIGHT};
use gpui::prelude::FluentBuilder;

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
        let accent = self.style_settings().accent();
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
                b.px_4()
                    .bg(if self.style_settings().dark() {
                        accent
                    } else {
                        accent.blend(rgba(0x00000028))
                    })
                    .text_color(rgb(if self.style_settings().dark() {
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
        rgb(if self.style_settings().dark() {
            0x465265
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
        let accent = self.style_settings().accent();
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
            .size(px(30.))
            .flex_shrink_0()
            .group("tool-icon")
            .rounded(px(6.))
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
                glyph(path, 18., if active { accent } else { self.icon_ink() })
                    .when(!disabled, |icon| {
                        icon.group_hover("tool-icon", move |s| s.text_color(accent))
                    }),
            )
    }
    pub fn build_state(&self) -> (&'static str, &'static str, Rgba) {
        if self.busy {
            (
                "icons/loader-circle.svg",
                "编译中",
                self.style_settings().accent(),
            )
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
                    .text_color(self.style_settings().accent())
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
}
impl Render for Workspace {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = self.style_settings();
        let (base, card, line, ink, muted) = if s.dark() {
            (0x252d39, 0x303947, 0x465265, 0xe9eff7, 0xb0bfd1)
        } else {
            (0xeff3f6, 0xffffff, 0xdce4eb, 0x213040, 0x617386)
        };
        let button = |id, label, cmd, active| self.button(id, label, cmd, active, cx);
        let chrome = Chrome::current(w);
        #[cfg(test)]
        let chrome = self.test_chrome.unwrap_or(chrome);
        let mac = cfg!(target_os = "macos");
        let group = || {
            row()
                .gap(px(1.))
                .p(px(2.))
                .rounded(px(8.))
                .flex_shrink_0()
                .bg(rgb(if s.dark() { 0x252d39 } else { 0xf0f3f7 }))
        };
        let tool = |path, tip, cmd| self.icon(path, tip, cmd, cx);
        let toolbar = row()
            .debug_selector(|| "header".into())
            .gap(px(7.))
            .flex_shrink_0()
            .h(px(HEIGHT))
            .pl(px(12.))
            .pr(px(if chrome == Chrome::Windows { 0. } else { 12. }))
            .bg(rgb(card))
            .border_b_1()
            .border_color(rgb(line))
            .when_else(
                self.preferences,
                |bar| {
                    bar.child(tool(
                        "phosphor-regular/arrow-left",
                        "返回文稿",
                        Command::Preferences,
                    ))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.tr("设置")),
                    )
                    .child(self.header_space(chrome, cx))
                    .child(
                        button("apply", "应用", Command::ApplySettings, true)
                            .debug_selector(|| "settings-apply".into())
                            .text_sm()
                            .h(px(30.)),
                    )
                },
                |bar| {
                    bar.child(
                        group()
                            .debug_selector(|| "file-group".into())
                            .child(tool(
                                "phosphor-regular/file-plus",
                                "新建文稿",
                                Command::NewMenu,
                            ))
                            .child(tool(
                                "phosphor-regular/folder-open",
                                if mac {
                                    "打开  ⌘O"
                                } else {
                                    "打开  Ctrl+O"
                                },
                                Command::Open,
                            ))
                            .child(tool(
                                "phosphor-regular/floppy-disk",
                                if mac {
                                    "保存  ⌘S"
                                } else {
                                    "保存  Ctrl+S"
                                },
                                Command::Save(false),
                            ))
                            .child(tool(
                                "phosphor-regular/floppy-disk-back",
                                if mac {
                                    "另存为  ⇧⌘S"
                                } else {
                                    "另存为  Ctrl+Shift+S"
                                },
                                Command::Save(true),
                            )),
                    )
                    .child(
                        group()
                            .child(tool("phosphor-regular/sigma", "公式与符号", Command::Math))
                            .child(tool(
                                "phosphor-regular/magnifying-glass",
                                "查找与替换",
                                Command::Find,
                            )),
                    )
                    .child(self.header_space(chrome, cx))
                    .child(
                        group()
                            .child(tool(
                                "phosphor-regular/sidebar",
                                "侧栏",
                                Command::Toggle(Panel::Sidebar),
                            ))
                            .child(tool(
                                "phosphor-regular/note-pencil",
                                "编辑器",
                                Command::Toggle(Panel::Editor),
                            ))
                            .child(tool(
                                "phosphor-regular/file-pdf",
                                "预览",
                                Command::Toggle(Panel::Preview),
                            )),
                    )
                    .when(self.format == Format::Latex, |b| {
                        b.child(self.segments(
                            "compile-mode",
                            [
                                ("手动", Command::Mode(false)),
                                ("自动", Command::Mode(true)),
                            ],
                            s.latex_auto,
                            cx,
                        ))
                    })
                    .child(
                        group()
                            .when(self.format == Format::Latex, |v| {
                                v.child(tool(
                                    "phosphor-regular/trash",
                                    "清理当前文稿的 build 编译文件",
                                    Command::Clean,
                                ))
                            })
                            .child(tool(
                                if self.busy {
                                    "phosphor-regular/circle-notch"
                                } else {
                                    "phosphor-regular/play"
                                },
                                if mac {
                                    "立即编译  ⌘Enter"
                                } else {
                                    "立即编译  Ctrl+Enter"
                                },
                                Command::Build,
                            ))
                            .child(tool(
                                "phosphor-regular/file-arrow-down",
                                "导出 PDF",
                                Command::Export,
                            )),
                    )
                    .child(tool(
                        "phosphor-regular/gear-six",
                        if mac {
                            "设置  ⌘,"
                        } else {
                            "设置  Ctrl+,"
                        },
                        Command::Preferences,
                    ))
                },
            )
            .when(chrome != Chrome::Native, |bar| {
                bar.child(self.window_buttons(chrome, w.is_maximized(), cx))
            });
        let mut bar = row().px_4().py_2().bg(rgb(card));
        for f in [Format::Markdown, Format::Typst, Format::Latex] {
            bar = bar.child(button(f.info().1, f.info().0, Command::New(f), false));
        }
        let editor = Input::new(&self.editor)
            .appearance(false)
            .pl(px(if s.line_numbers { 8. } else { 16. }))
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
            .child(div().flex_1().min_h_0().py_3().pr_2().child(editor));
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
            .child(self.icon(
                "phosphor-regular/caret-left",
                "上一页",
                Command::Page(-1),
                cx,
            ))
            .child(format!("{} / {count}", (self.page + 1).min(count)))
            .child(self.icon(
                "phosphor-regular/caret-right",
                "下一页",
                Command::Page(1),
                cx,
            ))
            .child(tool("phosphor-regular/minus", "缩小", Command::Zoom(-10)))
            .child(format!("{}%", self.zoom))
            .child(tool("phosphor-regular/plus", "放大", Command::Zoom(10)));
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
        let preview = column().flex_1().h_full().child(controls).child(paper);
        column()
            .size_full()
            .bg(rgb(base))
            .text_color(rgb(ink))
            .text_size(px(s.ui_size as f32))
            .when(!s.ui.is_empty(), |v| v.font_family(s.ui.clone()))
            .when_else(
                self.preferences,
                |v| {
                    v.on_action(
                        cx.listener(|s, _: &Save, w, cx| s.handle(Command::ApplySettings, w, cx)),
                    )
                    .on_action(cx.listener(|s, _: &CloseDocument, w, cx| {
                        s.handle(Command::Preferences, w, cx)
                    }))
                },
                |v| {
                    v.on_action(cx.listener(|s, _: &NextDocument, w, cx| s.cycle(1, w, cx)))
                        .on_action(cx.listener(|s, _: &PreviousDocument, w, cx| s.cycle(-1, w, cx)))
                        .on_action(cx.listener(|s, _: &CloseDocument, w, cx| {
                            s.handle(Command::CloseDoc(s.id), w, cx)
                        }))
                        .on_action(cx.listener(|s, _: &Open, w, cx| s.handle(Command::Open, w, cx)))
                        .on_action(
                            cx.listener(|s, _: &Save, w, cx| s.handle(Command::Save(false), w, cx)),
                        )
                        .on_action(
                            cx.listener(|s, _: &SaveAs, w, cx| {
                                s.handle(Command::Save(true), w, cx)
                            }),
                        )
                        .on_action(
                            cx.listener(|s, _: &Build, w, cx| s.handle(Command::Build, w, cx)),
                        )
                },
            )
            .on_action(
                cx.listener(|s, _: &Preferences, w, cx| s.handle(Command::Preferences, w, cx)),
            )
            .child(toolbar)
            .when_else(
                self.preferences,
                |v| v.child(self.settings_panel(cx)),
                |v| {
                    v.child(self.name_bar(cx).bg(rgb(card)))
                        .when(self.new_menu, |v| v.child(bar))
                        .when(self.math_open, |v| v.child(self.math_panel(cx)))
                        .child(
                            div()
                                .flex()
                                .flex_1()
                                .min_h_0()
                                .when(self.panels[0], |v| v.child(self.sidebar(cx)))
                                .when(self.panels[1], |v| v.child(source))
                                .when(self.panels[2], |v| v.child(preview))
                                .child(self.scroll_probe(width, cx)),
                        )
                },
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
