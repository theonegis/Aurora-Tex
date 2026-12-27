//! Shared control geometry for the header, pane strips and preferences.
use super::*;
use crate::header::{Chrome, HEIGHT};
use crate::view::{row, spacer};
use gpui::prelude::FluentBuilder;
use gpui_component::tooltip::Tooltip;

impl Workspace {
    /// One outline for the set. Each following cell owns the 1px seam, including
    /// its hit area. Only the outside corners round on hover, selection or press.
    pub fn joined(&self, height: f32, cells: impl IntoIterator<Item = Stateful<Div>>) -> Div {
        let dark = self.style_settings().dark();
        let outer = rgba(if dark { 0xffffff16 } else { 0x00000014 });
        let seam = rgba(if dark { 0xffffff12 } else { 0x00000010 });
        let track = rgba(if dark { 0xffffff0d } else { 0x0000000a });
        let mut group = row()
            .gap_0()
            .h(px(height))
            .flex_shrink_0()
            .rounded(px(7.))
            .bg(track)
            .border_1()
            .border_color(outer);
        let mut cells = cells.into_iter().enumerate().peekable();
        while let Some((i, cell)) = cells.next() {
            group = group.child(
                cell.rounded_none()
                    .flex_shrink_0()
                    .h(px(height - 2.))
                    .when(i == 0, |v| v.rounded_tl(px(6.)).rounded_bl(px(6.)))
                    .when(i != 0, |v| v.border_l_1().border_color(seam))
                    .when(cells.peek().is_none(), |v| {
                        v.rounded_tr(px(6.)).rounded_br(px(6.))
                    }),
            );
        }
        group
    }

    pub fn segments(
        &self,
        id: &'static str,
        items: [(&'static str, Command); 2],
        second: bool,
        cx: &Context<Self>,
    ) -> Div {
        let hover = self.hover_fill();
        let active = self.active_fill();
        self.joined(
            32.,
            items.into_iter().enumerate().map(|(index, (label, cmd))| {
                let selected = second == (index == 1);
                row()
                    .id((id, index))
                    .debug_selector(move || format!("{id}-{index}").into())
                    .justify_center()
                    .whitespace_nowrap()
                    .w(px(if id == "language" { 94. } else { 78. }))
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .when_else(
                        selected,
                        |v| {
                            v.bg(self.elevated())
                                .shadow_xs()
                                .text_color(self.icon_ink())
                                .font_weight(FontWeight::SEMIBOLD)
                        },
                        |v| {
                            v.text_color(self.muted_ink())
                                .cursor_pointer()
                                .hover(move |v| v.bg(hover))
                                .active(move |v| v.bg(active))
                                .on_click(cx.listener(move |app, _, w, cx| app.handle(cmd, w, cx)))
                        },
                    )
                    .child(self.tr(label))
            }),
        )
    }

    fn tool_group(&self, height: f32, buttons: impl IntoIterator<Item = Stateful<Div>>) -> Div {
        row()
            .gap_0()
            .h(px(height))
            .flex_shrink_0()
            .children(buttons)
    }

    pub fn toolbar(&self, chrome: Chrome, w: &Window, cx: &Context<Self>) -> Div {
        use Command::*;
        let s = self.style_settings();
        let mac = cfg!(target_os = "macos");
        let tex = self.format == Format::Latex;
        let width = workbench::content_width(w);
        let compact = width
            < if chrome == Chrome::Windows {
                1090.
            } else {
                1040.
            };
        let cell = if compact { 28. } else { 31. };
        let tool = |path, tip, cmd| self.icon(path, tip, cmd, cx).w(px(cell));
        let gap = px(if compact { 3. } else { 7. });
        let shell = |bar: Div| {
            bar.when(matches!(chrome, Chrome::Windows | Chrome::Linux), |bar| {
                bar.child(self.window_buttons(chrome, w, cx))
            })
        };
        let bar = row()
            .debug_selector(|| "header".into())
            .h(px(HEIGHT))
            .gap(gap)
            .flex_shrink_0();
        if self.preferences {
            let bar = bar
                .pl(px(12.))
                .pr(px(if chrome == Chrome::Windows { 0. } else { 12. }));
            shell(
                bar.child(tool("lucide/arrow-left", "返回文稿", Preferences))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.tr("设置")),
                    )
                    .child(self.header_space(chrome, w, cx))
                    .child(
                        self.button("apply", "应用", ApplySettings, true, cx)
                            .debug_selector(|| "settings-apply".into())
                            .text_sm()
                            .h(px(30.)),
                    ),
            )
        } else {
            let files = self
                .tool_group(
                    30.,
                    [
                        tool(
                            "lucide/file-plus",
                            if mac {
                                "新建文稿  ⌘N"
                            } else {
                                "新建文稿  Ctrl+N"
                            },
                            NewMenu,
                        ),
                        tool(
                            "lucide/folder-open",
                            if mac {
                                "打开  ⌘O"
                            } else {
                                "打开  Ctrl+O"
                            },
                            Open,
                        ),
                        tool(
                            "lucide/floppy-disk",
                            if mac {
                                "保存  ⌘S"
                            } else {
                                "保存  Ctrl+S"
                            },
                            Save(false),
                        ),
                        tool(
                            "lucide/floppy-disk-back",
                            if mac {
                                "另存为  ⇧⌘S"
                            } else {
                                "另存为  Ctrl+Shift+S"
                            },
                            Save(true),
                        ),
                    ],
                )
                .debug_selector(|| "file-group".into());
            let history = self.tool_group(
                30.,
                [
                    tool("lucide/caret-left", "上一个编辑位置", History(false)),
                    tool("lucide/caret-right", "下一个编辑位置", History(true)),
                ],
            );
            let writing = self.tool_group(
                30.,
                [
                    tool("lucide/magnifying-glass", "查找与替换", Find),
                    tool(
                        "lucide/equals",
                        if mac {
                            "转到行  ⌘L"
                        } else {
                            "转到行  Ctrl+L"
                        },
                        Prompt(false),
                    ),
                    tool("lucide/sigma", "公式与符号", Math),
                    tool("lucide/add-square", "插入与格式", InsertMenu),
                    tool(
                        "lucide/command",
                        if mac {
                            "命令面板  ⌘K"
                        } else {
                            "命令面板  Ctrl+K"
                        },
                        CommandPalette,
                    ),
                ],
            );
            let layout = self
                .joined(
                    30.,
                    [
                        tool("lucide/sidebar", "侧栏", Toggle(Panel::Sidebar)),
                        tool("lucide/note-pencil", "编辑器", Toggle(Panel::Editor)),
                        tool("lucide/file-pdf", "预览", Toggle(Panel::Preview)),
                    ],
                )
                .debug_selector(|| "layout-group".into());
            let focus = self.nav.restore.is_some();
            let arrange = self.tool_group(
                30.,
                [
                    tool("lucide/arrows-left-right", "交换编辑与预览位置", SwapPanes),
                    tool(
                        if focus {
                            "lucide/arrows-in-simple"
                        } else {
                            "lucide/arrows-out-simple"
                        },
                        if focus {
                            "退出专注模式  F8"
                        } else {
                            "专注写作  F8"
                        },
                        FocusMode,
                    ),
                ],
            );
            let build = self
                .icon(
                    if self.busy {
                        "lucide/circle-notch"
                    } else {
                        "lucide/play"
                    },
                    if mac {
                        "立即编译  ⌘Enter"
                    } else {
                        "立即编译  Ctrl+Enter"
                    },
                    Build,
                    cx,
                )
                .w(px(if compact { 32. } else { 36. }));
            let divider = || {
                div()
                    .w(px(1.))
                    .h(px(16.))
                    .flex_shrink_0()
                    .bg(rgba(if s.dark() { 0xffffff1c } else { 0x00000018 }))
            };
            let export = tool("lucide/file-arrow-down", "导出 PDF", Export);
            // Equal flexible wings keep editing commands centered even when
            // the document format or the compositor's window controls change.
            let wing = || row().h_full().gap(gap).flex_1().min_w_0();
            let inset = || div().w(px(12.) - gap).flex_shrink_0();
            let bar = bar.gap_0();
            let left = wing().child(inset()).child(files).child(divider());
            let left = if tex {
                let mode = tool(
                    "lucide/arrows-clockwise",
                    if s.latex_auto {
                        "自动编译已开启，点击切换为手动"
                    } else {
                        "手动编译，点击开启自动编译"
                    },
                    Mode(!s.latex_auto),
                );
                left.child(self.joined(30., [self.engine_button(cx), mode, build]))
                    .child(tool("lucide/trash", "清理当前文稿的 build 编译文件", Clean))
                    .child(divider())
            } else if self.format == Format::Typst {
                left.child(build).child(divider())
            } else {
                left
            };
            let left = left.child(export).child(
                self.header_space(chrome, w, cx)
                    .debug_selector(|| "header-space-left".into()),
            );
            let editing = row()
                .debug_selector(|| "editing-group".into())
                .h_full()
                .gap(gap)
                .flex_shrink_0()
                .child(history)
                .child(divider())
                .child(writing);
            let right = wing()
                .child(self.header_space(chrome, w, cx))
                .child(layout)
                .child(arrange)
                .child(divider())
                .child(tool(
                    "lucide/gear-six",
                    if mac {
                        "设置  ⌘,"
                    } else {
                        "设置  Ctrl+,"
                    },
                    Preferences,
                ));
            let right = shell(right).when(chrome != Chrome::Windows, |v| v.child(inset()));
            bar.child(left).child(editing).child(right)
        }
    }

    pub fn preview_controls(&self, w: &Window, cx: &Context<Self>) -> impl IntoElement {
        use Command::*;
        let width = self.preview_width(w);
        let compact = width < 375.;
        let n = self.images.len();
        let markdown = self.format == Format::Markdown;
        let tool = |path, tip, cmd| {
            self.icon(path, tip, cmd, cx)
                .w(px(if compact { 26. } else { 29. }))
        };
        let readout = |id: &'static str, tip: &'static str, value: String, cmd| {
            let hover = self.hover_fill();
            let active = self.active_fill();
            let tip = self.tr(tip);
            row()
                .id(id)
                .debug_selector(move || id.into())
                .justify_center()
                .px(px(if compact { 4. } else { 7. }))
                .min_w(px(if compact { 45. } else { 52. }))
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
                .when(n > 0 || markdown, |v| {
                    v.cursor_pointer()
                        .hover(move |v| v.bg(hover))
                        .active(move |v| v.bg(active))
                        .on_click(cx.listener(move |app, _, w, cx| app.handle(cmd, w, cx)))
                })
                .child(
                    div()
                        // Optical centering for Linux digits beside the square SVGs.
                        .when(cfg!(target_os = "linux"), |v| {
                            v.pt(px(3. / w.scale_factor()))
                        })
                        .child(value),
                )
        };
        let pages = self.joined(
            28.,
            [
                tool("lucide/caret-left", "上一页", Page(-1)),
                readout(
                    "page-number",
                    "转到页",
                    if n == 0 {
                        "—".into()
                    } else {
                        format!("{} / {n}", (self.page + 1).min(n))
                    },
                    Prompt(true),
                ),
                tool("lucide/caret-right", "下一页", Page(1)),
            ],
        );
        let zoom = self.joined(
            28.,
            [
                tool("lucide/minus", "缩小", Zoom(-10)),
                readout(
                    "actual-zoom",
                    "恢复 100%",
                    format!("{}%", self.zoom),
                    ResetZoom,
                ),
                tool("lucide/plus", "放大", Zoom(10)),
            ],
        );
        let view_tools = {
            let mut items = vec![tool("lucide/fit-width", "适配整页 / 宽度", FitPage)];
            if self.style_settings().dark() && !compact {
                items.push(tool("lucide/moon", "深色护眼纸张", ToggleEyeCare));
            }
            items.push(tool(
                "lucide/arrow-square-out",
                "系统阅读器打开 PDF",
                OpenExternalPdf,
            ));
            self.joined(28., items)
        };
        row()
            .id("preview-controls")
            .when(self.inset() > 0., |v| v.rounded_t(px(workbench::RADIUS)))
            .debug_selector(|| "preview-strip".into())
            .h(px(workbench::STRIP))
            .gap(px(if compact { 5. } else { 8. }))
            .px_2()
            .flex_shrink_0()
            .bg(self.chrome_bar())
            .border_b_1()
            .border_color(self.line())
            .when(width > 500., |v| {
                v.child(
                    row()
                        .gap_2()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(self.icon_ink())
                        .child(self.section_icon(if markdown {
                            "lucide/book-open"
                        } else {
                            "lucide/file-pdf"
                        }))
                        .child(if self.format == Format::Markdown {
                            self.tr("阅读预览")
                        } else {
                            "PDF"
                        }),
                )
            })
            .child(spacer())
            .when(!markdown, |v| v.child(pages))
            .child(zoom)
            .child(view_tools)
            .when(self.panels[1], |v| {
                let linked = self.settings.linked_scroll;
                let sync = tool(
                    if linked {
                        "lucide/link-simple"
                    } else {
                        "lucide/link-simple-break"
                    },
                    if linked {
                        "关闭同步滚动"
                    } else {
                        "开启同步滚动"
                    },
                    QuickSync,
                );
                let reveal = tool(
                    "lucide/note-pencil",
                    if markdown {
                        "定位到预览中的当前段落"
                    } else {
                        "定位光标所在的 PDF 位置"
                    },
                    Reveal,
                );
                v.child(self.joined(28., [reveal, sync]))
            })
    }
}

#[cfg(test)]
mod tests {
    use crate::{bind_workspace_keys, settings::Appearance, Command, Format, Root, Workspace};
    use gpui::{px, size, AppContext, TestAppContext};

    #[gpui::test]
    fn formula_categories_and_insertion(cx: &mut TestAppContext) {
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
                app.settings.english = true;
                app.load(None, Format::Latex, String::new(), w, cx);
                app.handle(Command::Math, w, cx);
            })
        });
        cx.run_until_parked();
        for (name, sections) in crate::math::CATEGORIES {
            let tab = cx.debug_bounds(name).unwrap();
            cx.simulate_click(tab.center(), Default::default());
            cx.run_until_parked();
            let menu = cx.debug_bounds("toolbar-popup").unwrap();
            assert!(menu.bottom() < px(580.));
            for section in *sections {
                for (_, _, typst) in section.items {
                    let button = cx.debug_bounds(typst).unwrap();
                    assert!(button.left() >= menu.left() && button.right() <= menu.right());
                    assert!(button.top() > tab.bottom() && button.bottom() <= menu.bottom());
                }
            }
        }
        let tab = cx.debug_bounds("线性代数").unwrap();
        cx.simulate_click(tab.center(), Default::default());
        cx.run_until_parked();
        let i = crate::math::items()
            .position(|(_, _, t)| *t == "mat(a,b;c,d)")
            .unwrap();
        let button = cx.debug_bounds("mat(a,b;c,d)").unwrap();
        cx.simulate_click(button.center(), Default::default());
        cx.run_until_parked();
        cx.update(|_, cx| {
            let app = view.read(cx);
            assert!(!app.math_open);
            assert_eq!(
                app.editor.read(cx).value().as_str(),
                crate::math::snippet(i, Format::Latex, "")
            );
        });
    }

    #[gpui::test]
    fn segmented_controls_and_menu_switching(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        cx.update(bind_workspace_keys);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.settings.latex_auto = false;
                app.settings.appearance = Appearance::Dark;
                app.settings.english = true;
                app.settings.apply(cx);
                app.load(None, Format::Latex, String::new(), w, cx);
            })
        });
        for width in [940., 1260.] {
            cx.simulate_resize(size(px(width), px(650.)));
            cx.run_until_parked();
            let find = cx.debug_bounds("icon-lucide/magnifying-glass").unwrap();
            let jump = cx.debug_bounds("icon-lucide/equals").unwrap();
            let math = cx.debug_bounds("icon-lucide/sigma").unwrap();
            assert!(find.right() <= jump.left() && jump.right() <= math.left());
            let layout = cx.debug_bounds("layout-group").unwrap();
            let edit = cx.debug_bounds("editing-group").unwrap();
            let export = cx.debug_bounds("icon-lucide/file-arrow-down").unwrap();
            assert!(
                (edit.center().x - px(width / 2.)).abs() <= px(1.),
                "{edit:?}"
            );
            assert!(export.right() < edit.left() && edit.right() < layout.left());

            let sidebar = cx.debug_bounds("toggle-sidebar").unwrap();
            let editor = cx.debug_bounds("toggle-editor").unwrap();
            let paper = cx.debug_bounds("toggle-preview").unwrap();
            assert_eq!(sidebar.left(), layout.left() + px(1.));
            assert_eq!(sidebar.right(), editor.left());
            assert_eq!(editor.right(), paper.left());
            assert_eq!(paper.right() + px(1.), layout.right());
            assert_eq!(editor.size.height, layout.size.height - px(2.));
            let zoom = cx.debug_bounds("actual-zoom").unwrap();
            assert_eq!(cx.debug_bounds("zoom--10").unwrap().right(), zoom.left());
            assert_eq!(cx.debug_bounds("zoom-10").unwrap().left(), zoom.right());
            let nav = cx.debug_bounds("side-tab-1").unwrap();
            cx.simulate_click(nav.center(), Default::default());
            cx.run_until_parked();
            assert_eq!(nav, cx.debug_bounds("side-tab-1").unwrap());
            assert_eq!(cx.debug_bounds("side-tab-0").unwrap().right(), nav.left());
            cx.simulate_click(paper.center(), Default::default());
            cx.simulate_click(editor.center(), Default::default());
            cx.update(|_, cx| assert_eq!(view.read(cx).panels, [true, true, false]));
            cx.simulate_click(paper.center(), Default::default());
            cx.update(|_, cx| assert_eq!(view.read(cx).panels, [true, true, true]));
        }
        let a = cx.debug_bounds("engine-choice").unwrap();
        let b = cx.debug_bounds("compile-mode").unwrap();
        assert_eq!(a.right(), b.left());
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-n"
        } else {
            "ctrl-n"
        });
        cx.run_until_parked();
        cx.update(|_, cx| assert!(view.read(cx).new_menu));
        for (button, expected) in [
            ("icon-lucide/sigma", (true, false)),
            ("engine-choice", (false, true)),
            ("engine-choice", (false, false)),
        ] {
            let pos = cx.debug_bounds(button).unwrap().center();
            cx.simulate_click(pos, Default::default());
            cx.run_until_parked();
            cx.update(|_, cx| {
                let app = view.read(cx);
                assert!(!app.new_menu);
                assert_eq!(
                    (app.math_open, app.nav.engines.is_some()),
                    expected,
                    "{button}"
                );
            });
        }
        cx.update(|w, cx| view.update(cx, |app, cx| app.handle(Command::Rename, w, cx)));
        cx.run_until_parked();
        cx.simulate_keystrokes("a");
        cx.update(|_, cx| {
            let input = &view.read(cx).rename.as_ref().unwrap().0;
            assert_eq!(input.read(cx).value().as_str(), "a.tex");
        });
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        cx.update(|_, cx| assert!(view.read(cx).rename.is_none()));
        let edit = cx.debug_bounds("editing-group").unwrap();
        for format in [Format::Markdown, Format::Typst] {
            cx.update(|w, cx| {
                view.update(cx, |app, cx| {
                    app.settings.typst_cli = None;
                    app.load(None, format, String::new(), w, cx);
                })
            });
            cx.run_until_parked();
            assert_eq!(cx.debug_bounds("editing-group").unwrap(), edit);
        }
        cx.update(|w, cx| view.update(cx, |app, cx| app.handle(Command::Preferences, w, cx)));
        cx.run_until_parked();
        assert_eq!(
            cx.debug_bounds("language-0").unwrap().right(),
            cx.debug_bounds("language-1").unwrap().left()
        );
    }
}
