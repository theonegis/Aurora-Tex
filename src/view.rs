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
        let fill = self.style_settings().header_accent();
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
                b.px_4().bg(fill).border_color(fill).text_color(rgb(
                    if self.style_settings().dark() {
                        0x102e30
                    } else {
                        0xffffff
                    },
                ))
            })
            .hover(move |b| {
                if active {
                    b.bg(fill.blend(rgba(0xffffff10)))
                } else {
                    b.bg(Rgba { a: 0.14, ..accent }).text_color(fill)
                }
            })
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
            Command::History(forward) => !self.can_navigate(forward),
            Command::Page(d) => {
                self.images.is_empty()
                    || if d < 0 {
                        self.page == 0
                    } else {
                        self.page + 1 >= self.images.len()
                    }
            }
            Command::Zoom(d) => {
                self.images.is_empty()
                    || if d < 0 {
                        self.zoom <= 50
                    } else {
                        self.zoom >= 220
                    }
            }
            Command::Export => self.preview.is_none(),
            Command::Clean => self.busy || self.path.is_none(),
            _ => false,
        };
        let active = match cmd {
            Command::Preferences => self.preferences,
            Command::Math => self.math_open,
            Command::Toggle(p) => self.panels[p as usize],
            Command::NewMenu => self.new_menu,
            Command::QuickSync => self.settings.linked_scroll,
            Command::FocusMode => self.nav.restore.is_some(),
            _ => false,
        };
        let primary = matches!(cmd, Command::Build);
        let fill = self.style_settings().header_accent();
        let foreground = if primary {
            rgb(if self.settings.dark() {
                0x182534
            } else {
                0xffffff
            })
        } else if active {
            fill
        } else {
            self.icon_ink()
        };
        row()
            .id(path)
            .size(px(30.))
            .flex_shrink_0()
            .group(path)
            .rounded(px(6.))
            .justify_center()
            .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(tip).build(w, cx))
            .when(active, |b| {
                b.bg(Rgba { a: 0.14, ..accent }).text_color(accent)
            })
            .when(disabled, |b| b.opacity(0.36))
            .when(primary, |v| {
                v.bg(fill)
                    .w(px(36.))
                    .cursor_pointer()
                    .hover(move |v| v.bg(fill.blend(rgba(0xffffff10))))
                    .on_click(cx.listener(move |app, _, w, cx| app.handle(cmd, w, cx)))
            })
            .when(!disabled && !primary, |b| {
                b.cursor_pointer()
                    .hover(move |b| b.bg(Rgba { a: 0.20, ..accent }).text_color(accent))
                    .active(move |b| b.bg(Rgba { a: 0.28, ..accent }))
                    .on_click(cx.listener(move |s, _, w, cx| s.handle(cmd, w, cx)))
            })
            .child(
                glyph(path, 18., foreground).when(!disabled && !primary, |icon| {
                    icon.group_hover(path, move |s| s.text_color(fill))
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
    pub(crate) fn math_panel(&self, cx: &Context<Self>) -> Div {
        let mut panel = column().px_4().py_2().gap_2();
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
        let compact = w.viewport_size().width < px(1050.);
        let group = || row().gap(px(1.)).flex_shrink_0();
        let divider = || {
            div()
                .h(px(16.))
                .w(px(1.))
                .bg(rgba(if s.dark() { 0xffffff29 } else { 0x293e5528 }))
                .flex_shrink_0()
        };
        let tool = |path, tip, cmd| self.icon(path, tip, cmd, cx);
        let toolbar = row()
            .debug_selector(|| "header".into())
            .gap(px(if compact { 3. } else { 7. }))
            .flex_shrink_0()
            .h(px(HEIGHT))
            .pl(px(12.))
            .pr(px(if chrome == Chrome::Windows { 0. } else { 12. }))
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
                    .child(divider())
                    .child(
                        group()
                            .child(tool("phosphor-regular/sigma", "公式与符号", Command::Math))
                            .child(tool(
                                "phosphor-regular/magnifying-glass",
                                "查找与替换",
                                Command::Find,
                            )),
                    )
                    .child(divider())
                    .child(
                        group()
                            .child(tool(
                                "phosphor-regular/caret-left",
                                "上一个编辑位置",
                                Command::History(false),
                            ))
                            .child(tool(
                                "phosphor-regular/caret-right",
                                "下一个编辑位置",
                                Command::History(true),
                            ))
                            .when(!(compact && self.format == Format::Latex), |v| {
                                v.child(tool(
                                    "phosphor-regular/hash",
                                    if mac {
                                        "转到行  ⌘L"
                                    } else {
                                        "转到行  Ctrl+L"
                                    },
                                    Command::Prompt(false),
                                ))
                            }),
                    )
                    .child(self.header_space(chrome, cx))
                    .child(
                        group()
                            .bg(if s.mica {
                                rgba(if s.dark() { 0x101b2b65 } else { 0xffffff82 })
                            } else {
                                self.well()
                            })
                            .rounded(px(8.))
                            .p(px(2.))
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
                    .when(self.panels[1] && self.panels[2], |v| {
                        v.child(tool(
                            "phosphor-regular/arrows-left-right",
                            "交换编辑与预览位置",
                            Command::SwapPanes,
                        ))
                    })
                    .child(tool(
                        if self.nav.restore.is_some() {
                            "phosphor-regular/arrows-in-simple"
                        } else {
                            "phosphor-regular/arrows-out-simple"
                        },
                        if self.nav.restore.is_some() {
                            "退出专注模式  F8"
                        } else {
                            "专注写作  F8"
                        },
                        Command::FocusMode,
                    ))
                    .child(divider())
                    .when(self.format == Format::Latex, |b| {
                        let b = b.child(self.engine_button(cx));
                        if compact {
                            let hint = self.tr(if s.latex_auto {
                                "切换为手动编译"
                            } else {
                                "切换为自动编译"
                            });
                            return b.child(
                                button(
                                    "toggle-mode",
                                    if s.latex_auto { "自动" } else { "手动" },
                                    Command::Mode(!s.latex_auto),
                                    false,
                                )
                                .text_size(px(12.))
                                .bg(self.well())
                                .h(px(30.))
                                .tooltip(move |w, cx| {
                                    gpui_component::tooltip::Tooltip::new(hint).build(w, cx)
                                }),
                            );
                        }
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
                    .child(divider())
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
            .when(matches!(chrome, Chrome::Windows | Chrome::Linux), |bar| {
                bar.child(self.window_buttons(chrome, w.is_maximized(), cx))
            });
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
            .w(px(self.source_width(w)))
            .flex_shrink_0()
            .h_full()
            .bg(rgb(card))
            .child(self.name_bar(cx))
            .child(
                div()
                    .flex()
                    .justify_center()
                    .flex_1()
                    .min_h_0()
                    .py_2()
                    .pr_1()
                    .child(
                        div()
                            .w_full()
                            .h_full()
                            .when(self.nav.restore.is_some(), |v| v.max_w(px(880.)))
                            .child(editor),
                    ),
            );
        let count = self.images.len();
        let small = self.preview_width(w) < 412.;
        let controls = row()
            .id("preview-controls")
            .debug_selector(|| "preview-strip".into())
            .h(px(workbench::STRIP))
            .gap(px(2.))
            .px_2()
            .flex_shrink_0()
            .bg(rgb(card))
            .border_b_1()
            .border_color(rgb(line))
            .text_sm()
            .when(!small, |v| {
                v.child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(muted))
                        .child(if self.format == Format::Markdown {
                            "PDF · A4"
                        } else {
                            "PDF"
                        }),
                )
                .child(spacer())
            })
            .child(tool(
                "phosphor-regular/caret-left",
                "上一页",
                Command::Page(-1),
            ))
            .child(
                row()
                    .id("page-selector")
                    .debug_selector(|| "page-number".into())
                    .tooltip({
                        let tip = self.tr("转到页");
                        move |w, cx| gpui_component::tooltip::Tooltip::new(tip).build(w, cx)
                    })
                    .px_1()
                    .h(px(26.))
                    .rounded_md()
                    .cursor_pointer()
                    .hover(move |v| v.bg(rgb(base)))
                    .child(format!("{} / {count}", (self.page + 1).min(count)))
                    .on_click(
                        cx.listener(|app, _, w, cx| app.handle(Command::Prompt(true), w, cx)),
                    ),
            )
            .child(tool(
                "phosphor-regular/caret-right",
                "下一页",
                Command::Page(1),
            ))
            .child(spacer())
            .child(tool("phosphor-regular/minus", "缩小", Command::Zoom(-10)))
            .child(
                row()
                    .id("actual-zoom")
                    .tooltip({
                        let tip = self.tr("恢复 100%");
                        move |w, cx| gpui_component::tooltip::Tooltip::new(tip).build(w, cx)
                    })
                    .justify_center()
                    .rounded_md()
                    .w(px(49.))
                    .h(px(26.))
                    .cursor_pointer()
                    .hover(move |v| v.bg(rgb(base)))
                    .child(format!("{}%", self.zoom))
                    .on_click(cx.listener(|app, _, w, cx| app.handle(Command::ResetZoom, w, cx))),
            )
            .child(tool("phosphor-regular/plus", "放大", Command::Zoom(10)))
            .when(self.panels[1] && !small, |v| {
                v.child(tool(
                    "phosphor-regular/note-pencil",
                    "定位光标所在的 PDF 位置",
                    Command::Reveal,
                ))
            })
            .when(self.panels[1], |v| {
                v.child(divider()).child(tool(
                    if s.linked_scroll {
                        "phosphor-regular/link-simple"
                    } else {
                        "phosphor-regular/link-simple-break"
                    },
                    "同步滚动",
                    Command::QuickSync,
                ))
            });
        let mut paper = div()
            .id(("paper", self.id))
            .track_scroll(&self.paper_scroll)
            .debug_selector(|| "paper-scroll".into())
            .flex_1()
            .min_h_0()
            .overflow_scroll()
            .px_4()
            .pb_4()
            .bg(rgb(if s.dark() { 0x222a36 } else { 0xe6ebf1 }));
        let width = self.page_width(w);
        if !self.images.is_empty() {
            paper = paper
                .flex()
                .flex_col()
                .gap(px(scroll::GAP))
                .when(self.zoom < 100, |v| v.items_center());
            for (index, (image, aspect)) in self.images.iter().enumerate() {
                let height = width * aspect;
                paper = paper.child(
                    div()
                        .flex_shrink_0()
                        .id(("pdf-page", index))
                        .relative()
                        .on_click(cx.listener(move |app, e: &ClickEvent, w, cx| {
                            if e.standard_click() && e.click_count() == 2 {
                                if let Err(err) = app.jump_source(index, e.position(), w, cx) {
                                    app.status = err.to_string();
                                }
                                cx.notify();
                            }
                        }))
                        .when(index == 0, |v| v.debug_selector(|| "page-box".into()))
                        .w(px(width))
                        .h(px(height))
                        .shadow_md()
                        .bg(rgb(0xffffff))
                        .child(
                            img(image.clone())
                                .when(index == 0, |v| v.debug_selector(|| "page-image".into()))
                                .w(px(width))
                                .h(px(height)),
                        )
                        .when_some(
                            self.linked
                                .marker
                                .as_ref()
                                .filter(|a| a.page == index && self.preview.is_some()),
                            |v, a| {
                                v.child(
                                    div()
                                        .absolute()
                                        .left(px((a.x * width - 3.).max(0.)))
                                        .top(px((a.y * height - 11.).max(0.)))
                                        .w(px(20.))
                                        .h(px(15.))
                                        .rounded_sm()
                                        .bg(s.accent())
                                        .opacity(0.36),
                                )
                            },
                        ),
                );
            }
        } else {
            paper = paper.child(
                column()
                    .items_center()
                    .justify_center()
                    .h_full()
                    .gap_3()
                    .text_center()
                    .text_color(rgb(muted))
                    .child(glyph("phosphor-regular/file-pdf", 36., rgb(muted)))
                    .child(div().text_sm().max_w(px(280.)).child(self.status_text()))
                    .when(
                        !self.busy
                            && self.timer.is_none()
                            && self.issues.is_empty()
                            && self.preview.is_none(),
                        |v| v.child(self.button("empty-build", "编译", Command::Build, true, cx)),
                    ),
            );
        }
        let preview = column().flex_1().h_full().child(controls).child(paper);
        column()
            .relative()
            .track_focus(&self.workspace_focus)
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
                    v.on_action(
                        cx.listener(|s, _: &FocusWriting, w, cx| {
                            s.handle(Command::FocusMode, w, cx)
                        }),
                    )
                    .on_action(
                        cx.listener(|s, _: &GoToLine, w, cx| {
                            s.handle(Command::Prompt(false), w, cx)
                        }),
                    )
                    .on_action(
                        cx.listener(|s, _: &RevealPdf, w, cx| s.handle(Command::Reveal, w, cx)),
                    )
                    .on_action(cx.listener(|s, _: &ProjectFind, w, cx| {
                        s.handle(Command::Tab(Tab::Search), w, cx)
                    }))
                    .on_action(cx.listener(|s, _: &NextDocument, w, cx| s.cycle(1, w, cx)))
                    .on_action(cx.listener(|s, _: &PreviousDocument, w, cx| s.cycle(-1, w, cx)))
                    .on_action(cx.listener(|s, _: &CloseDocument, w, cx| {
                        s.handle(Command::CloseDoc(s.id), w, cx)
                    }))
                    .on_action(cx.listener(|s, _: &Open, w, cx| s.handle(Command::Open, w, cx)))
                    .on_action(
                        cx.listener(|s, _: &Save, w, cx| s.handle(Command::Save(false), w, cx)),
                    )
                    .on_action(
                        cx.listener(|s, _: &SaveAs, w, cx| s.handle(Command::Save(true), w, cx)),
                    )
                    .on_action(cx.listener(|s, _: &Build, w, cx| s.handle(Command::Build, w, cx)))
                },
            )
            .on_action(
                cx.listener(|s, _: &Preferences, w, cx| s.handle(Command::Preferences, w, cx)),
            )
            .child(self.header(chrome, toolbar, w))
            .when_else(
                self.preferences,
                |v| v.child(self.settings_panel(cx)),
                |v| {
                    v.when(!self.panels[1], |v| v.child(self.name_bar(cx)))
                        .child(self.panes(source, preview, width, cx))
                        .on_mouse_move(
                            cx.listener(|app, e: &MouseMoveEvent, w, cx| {
                                app.move_divider(e, w, cx)
                            }),
                        )
                        .on_mouse_up(
                            MouseButton::Left,
                            cx.listener(|app, _, _, cx| {
                                if app.nav.resizing {
                                    app.nav.resizing = false;
                                    cx.notify();
                                }
                            }),
                        )
                        .on_key_down(cx.listener(|app, e: &KeyDownEvent, w, cx| {
                            if e.keystroke.key == "escape" && app.popup_open() {
                                app.dismiss(w, cx);
                                cx.notify();
                            }
                        }))
                },
            )
            .child(
                row()
                    .px_4()
                    .h(px(27.))
                    .gap_3()
                    .bg(rgb(card))
                    .border_t_1()
                    .border_color(rgb(line))
                    .text_color(rgb(muted))
                    .text_size(px(12.))
                    .flex_shrink_0()
                    .child(self.build_indicator(cx))
                    .child(divider())
                    .when(self.review && self.dirty(cx), |v| {
                        v.child(div().text_color(rgb(0xcd8122)).child(self.tr("待手动保存")))
                    })
                    .child(div().flex_1().truncate().child(self.status_text()))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(self.format.info().0),
                    )
                    .child(divider())
                    .child(
                        row()
                            .id("position")
                            .when(!self.preferences, |v| {
                                v.cursor_pointer().on_click(cx.listener(|app, _, w, cx| {
                                    app.handle(Command::Prompt(false), w, cx)
                                }))
                            })
                            .child({
                                let pos = self.editor.read(cx).cursor_position();
                                format!(
                                    "{} {}  ·  {} {}",
                                    self.tr("行"),
                                    pos.line + 1,
                                    self.tr("列"),
                                    pos.character + 1
                                )
                            }),
                    )
                    .child(divider())
                    .child(format!(
                        "{} {}   ·   UTF-8",
                        self.editor.read(cx).value().chars().count(),
                        self.tr("字符")
                    )),
            )
            .when(self.popup_open() && !self.preferences, |v| {
                v.child(self.overlay(chrome, w, cx))
            })
    }
}
