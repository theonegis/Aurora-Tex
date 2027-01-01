use super::*;
use crate::{
    header::glyph,
    view::{column, row, spacer},
};
use gpui::prelude::FluentBuilder;
use gpui_component::input::Position;

pub const WIDTH: f32 = 240.;
#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Outline,
    Files,
    Issues,
    Library,
    Search,
}
#[derive(Clone, Copy)]
pub enum Panel {
    Sidebar,
    Editor,
    Preview,
}

impl Format {
    pub(crate) fn badge_style(self) -> (&'static str, u32) {
        match self {
            Self::Markdown => ("tabler/markdown", 0x448ad2),
            Self::Typst => ("formats/typst", 0x219b96),
            Self::Latex => ("formats/latex", 0x9270d9),
        }
    }

    pub fn badge(self) -> Svg {
        let (path, color) = self.badge_style();
        glyph(path, 21., rgb(color))
    }
}
impl Workspace {
    pub fn jump(&mut self, line: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.panels[1] = true;
        self.preferences = false;
        self.editor.update(cx, |s, cx| {
            s.set_cursor_position(Position::new(line as u32, 0), w, cx)
        });
        self.status = format!("已定位到第 {} 行", line + 1);
    }
    pub fn begin_name(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let name = self
            .path
            .as_deref()
            .and_then(Path::file_name)
            .and_then(|s| s.to_str())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("{}.{}", self.tr("未命名"), self.format.info().1));
        let stem = Path::new(&name)
            .file_stem()
            .and_then(|s| s.to_str())
            .map_or(name.len(), str::len);
        let input = cx.new(|cx| {
            InputState::new(w, cx)
                .default_value(name)
                .validate(|s, _| !s.contains(['\r', '\n']))
        });
        let sub = cx.subscribe_in(&input, w, |app, _, event: &InputEvent, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                app.handle(Command::CommitName, w, cx);
            }
        });
        input.update(cx, |e, cx| e.select_bytes(0..stem, w, cx));
        self.rename = Some((input, sub));
    }
    pub fn name_bar(&self, cx: &Context<Self>) -> Div {
        let r = row()
            .debug_selector(|| "document-strip".into())
            .when(self.panels[1] && self.inset() > 0., |v| {
                v.rounded_t(px(workbench::RADIUS))
            })
            .h(px(workbench::STRIP))
            .bg(self.chrome_bar())
            .flex_shrink_0()
            .px_2()
            .border_b_1()
            .border_color(self.line());
        if let Some((input, _)) = &self.rename {
            return r
                .child(div().flex_1().min_w_0().child(Input::new(input)))
                .child(self.icon("tabler/check", "确认改名", Command::CommitName, cx))
                .child(self.icon("tabler/x", "取消", Command::CancelName, cx));
        }
        let close_tip = self.tr("关闭标签");
        let mut docs: Vec<_> = self.documents().collect();
        docs.sort_by_key(|d| d.id);
        let accent = self.settings.accent();
        let hover = self.hover_fill();
        let press = self.active_fill();
        let tab_width = (480. / docs.len() as f32).clamp(132., 192.);
        let mut tabs = row()
            .h_full()
            .text_size(px(13.))
            .gap(px(2.))
            .flex_1()
            .min_w_0()
            .id("documents")
            .overflow_x_scroll()
            .track_scroll(&self.tab_scroll);
        for doc in docs {
            let id = doc.id;
            let name = doc.name(self);
            let tip = format!(
                "{}  ·  {}",
                doc.path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| name.clone()),
                self.tr("双击修改文件名")
            );
            tabs = tabs.child(
                row()
                    .group("document-tab")
                    .debug_selector(move || format!("document-tab-{id}").into())
                    .gap_1()
                    .pl_2()
                    .pr_1()
                    .h(px(32.))
                    .w(px(tab_width))
                    .rounded(px(9.))
                    .flex_shrink_0()
                    .border_1()
                    .border_color(transparent_black())
                    .text_color(self.muted_ink())
                    .when_else(
                        id == self.id,
                        |v| {
                            v.bg(self.elevated())
                                .border_color(self.line())
                                .shadow_sm()
                                .text_color(self.settings.header_accent())
                                .font_weight(FontWeight::SEMIBOLD)
                        },
                        |v| v.hover(move |v| v.bg(hover)),
                    )
                    .child(
                        row()
                            .id(("document", id))
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .gap_1()
                            .cursor_pointer()
                            .tooltip(move |w, cx| {
                                gpui_component::tooltip::Tooltip::new(tip.clone()).build(w, cx)
                            })
                            .on_click(cx.listener(move |app, e: &ClickEvent, w, cx| {
                                app.handle(Command::SelectDoc(id), w, cx);
                                if e.click_count() == 2 {
                                    app.handle(Command::Rename, w, cx);
                                }
                            }))
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(move |app, e: &MouseDownEvent, w, cx| {
                                    app.handle(Command::TabContext(id, e.position), w, cx);
                                }),
                            )
                            .child(
                                doc.format
                                    .badge()
                                    .size(px(17.))
                                    .when(id != self.id, |v| v.text_color(self.muted_ink())),
                            )
                            .child(div().flex_1().min_w_0().truncate().child(name))
                            .when(doc.dirty(cx), |v| {
                                v.child(div().size(px(6.)).rounded_full().bg(accent))
                            }),
                    )
                    .child(
                        row()
                            .id(("close-doc", id))
                            .debug_selector(move || format!("close-doc-{id}").into())
                            .flex_shrink_0()
                            .when(id != self.id, |v| {
                                v.invisible().group_hover("document-tab", |v| v.visible())
                            })
                            .tooltip(move |w, cx| {
                                gpui_component::tooltip::Tooltip::new(close_tip).build(w, cx)
                            })
                            .size(px(20.))
                            .justify_center()
                            .rounded_md()
                            .cursor_pointer()
                            .hover(move |b| b.bg(hover))
                            .active(move |b| b.bg(press))
                            .child(glyph("tabler/x", 13., self.muted_ink()))
                            .on_click(cx.listener(move |app, _, w, cx| {
                                app.handle(Command::CloseDoc(id), w, cx)
                            })),
                    ),
            );
        }
        r.gap_1().child(tabs).child(
            row()
                .id("new-tab")
                .debug_selector(|| "new-tab".into())
                .size(px(28.))
                .flex_shrink_0()
                .justify_center()
                .rounded_md()
                .cursor_pointer()
                .hover(move |v| v.bg(hover))
                .active(move |v| v.bg(press))
                .tooltip({
                    let tip = self.tr("新建文稿");
                    move |w, cx| gpui_component::tooltip::Tooltip::new(tip).build(w, cx)
                })
                .child(glyph("tabler/plus", 16., self.icon_ink()))
                .on_click(cx.listener(|app, e: &ClickEvent, w, cx| {
                    app.handle(Command::NewMenu, w, cx);
                    if app.new_menu {
                        app.nav.new_tab = Some(e.position().x);
                    }
                })),
        )
    }
    pub fn sidebar(&self, cx: &Context<Self>) -> Div {
        let accent = self.settings.accent();
        let tint = self.tint();
        let hover = self.hover_fill();
        let press = self.active_fill();
        let empty = |path, message: &'static str| {
            column()
                .items_center()
                .gap_3()
                .px_3()
                .py_8()
                .text_center()
                .text_color(self.muted_ink())
                .child(glyph(path, 28., self.muted_ink()))
                .child(self.tr(message))
        };
        let strip = row()
            .debug_selector(|| "sidebar-strip".into())
            .rounded_t(px(workbench::RADIUS))
            .h(px(workbench::STRIP))
            .justify_center()
            .bg(self.chrome_bar())
            .flex_shrink_0()
            .border_b_1()
            .border_color(self.line());
        let tabs = self.joined(
            28.,
            [
                (Tab::Outline, "目录", "tabler/list-tree"),
                (Tab::Files, "文件", "tabler/folder-open"),
                (Tab::Search, "搜索", "tabler/search"),
                (Tab::Library, "文献", "tabler/book"),
                (Tab::Issues, "问题", "tabler/alert-circle"),
            ]
            .into_iter()
            .enumerate()
            .filter(|(_, (kind, _, _))| self.command_available(Command::Tab(*kind)))
            .map(|(i, (kind, label, icon))| {
                let selected = kind == self.tab;
                let ink = if selected {
                    self.settings.header_accent()
                } else {
                    self.muted_ink()
                };
                row()
                    .id(("tab", i))
                    .gap(px(4.))
                    .w(px(44.))
                    .debug_selector(move || format!("side-tab-{i}").into())
                    .justify_center()
                    .rounded_md()
                    .text_size(px(12.))
                    .text_color(ink)
                    .cursor_pointer()
                    .when_else(
                        selected,
                        |d| {
                            d.bg(self.elevated())
                                .shadow_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                        },
                        |d| d.hover(move |d| d.bg(hover)).active(move |d| d.bg(press)),
                    )
                    .child(glyph(icon, 17., ink))
                    .tooltip({
                        let tip = self.tr(label);
                        move |w, cx| gpui_component::tooltip::Tooltip::new(tip).build(w, cx)
                    })
                    .when(
                        kind == Tab::Issues
                            && self.active.as_ref().is_some_and(|d| !d.issues.is_empty()),
                        |v| {
                            v.child(div().size(px(6.)).rounded_full().bg(rgb(
                                if self.preview.is_some() {
                                    0xff9500
                                } else {
                                    0xff3b30
                                },
                            )))
                        },
                    )
                    .on_click(
                        cx.listener(move |app, _, w, cx| app.handle(Command::Tab(kind), w, cx)),
                    )
            }),
        );
        let mut list = div()
            .id(("sidebar", self.tab as usize))
            .overflow_y_scroll()
            .min_h_0()
            .flex_1()
            .p_2()
            .text_sm();
        let mut pane = column()
            .w(px(WIDTH))
            .flex_shrink_0()
            .h_full()
            .bg(self.sidebar_bg())
            .rounded(px(workbench::RADIUS))
            .child(strip.child(tabs));
        match self.tab {
            Tab::Search => return pane.child(self.search_panel(cx)),
            Tab::Library => return pane.child(self.library_panel(cx)),
            Tab::Outline => {
                pane = pane.child(
                    row()
                        .px_3()
                        .pt_3()
                        .pb_1()
                        .child(self.section_icon("tabler/list-tree"))
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(self.tr("目录")),
                        )
                        .child(spacer())
                        .child(
                            div()
                                .text_sm()
                                .text_color(self.muted_ink())
                                .child(self.headings.len().to_string()),
                        ),
                );
                if self.headings.is_empty() {
                    list = list.child(empty(
                        "tabler/file-text",
                        "添加章节标题后，目录会自动更新。",
                    ));
                }
                let current = self.editor.read(cx).cursor_position().line as usize;
                let active = self.headings.iter().rposition(|h| h.line <= current);
                for (i, h) in self.headings.iter().enumerate() {
                    let line = h.line;
                    list = list.child(
                        row()
                            .id(("heading", i))
                            .pl(px(7. + 12. * h.depth.min(7) as f32))
                            .pr_2()
                            .gap(px(7.))
                            .h(px(36.))
                            .mb(px(3.))
                            .rounded(px(9.))
                            .when(h.depth == 0, |v| v.font_weight(FontWeight::SEMIBOLD))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(if active == Some(i) {
                                        accent
                                    } else {
                                        self.muted_ink()
                                    })
                                    .child(format!("H{}", h.depth + 1)),
                            )
                            .cursor_pointer()
                            .when_else(
                                active == Some(i),
                                |d| d.bg(tint).text_color(accent),
                                |d| d.hover(move |d| d.bg(hover)),
                            )
                            .child(div().min_w_0().flex_1().truncate().child(h.title.clone()))
                            .child(div().text_xs().opacity(0.65).child((line + 1).to_string()))
                            .on_click(cx.listener(move |app, _, w, cx| {
                                app.handle(Command::Jump(line), w, cx)
                            })),
                    );
                }
            }
            Tab::Files => {
                pane = pane.child(
                    row()
                        .p_2()
                        .gap_1()
                        .child(self.button("folder", "选择文件夹", Command::Folder, false, cx))
                        .child(spacer())
                        .child(self.icon(
                            "tabler/file-plus",
                            "新建项目文件",
                            Command::NewProjectFile,
                            cx,
                        ))
                        .child(self.icon("tabler/refresh", "刷新", Command::Refresh, cx)),
                );
                if let Some(root) = &self.project.folder {
                    pane = pane.child(
                        div()
                            .px_3()
                            .pb_2()
                            .truncate()
                            .font_weight(FontWeight::BOLD)
                            .child(
                                root.file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .into_owned(),
                            ),
                    );
                    if self.project.files.is_empty() {
                        list = list.child(empty("tabler/file-text", "此目录没有支持的文稿"));
                    }
                    for (i, path) in self.project.files.iter().enumerate() {
                        let format = Format::detect(path).unwrap();
                        let pinned = self.project.master.as_ref() == Some(path);
                        let label = path
                            .strip_prefix(root)
                            .unwrap_or(path)
                            .display()
                            .to_string();
                        let tip = label.clone();
                        let master_tip = self.tr(if pinned {
                            "取消主文件"
                        } else {
                            "设为主文件"
                        });
                        list = list.child(
                            row()
                                .rounded(px(6.))
                                .gap_1()
                                .px_1()
                                .when_else(
                                    self.active.as_ref().and_then(|d| d.path.as_ref())
                                        == Some(path),
                                    |r| r.bg(tint),
                                    |r| r.hover(move |d| d.bg(hover)),
                                )
                                .child(
                                    row()
                                        .id(("file", i))
                                        .flex_1()
                                        .min_w_0()
                                        .py_1()
                                        .cursor_pointer()
                                        .tooltip(move |w, cx| {
                                            gpui_component::tooltip::Tooltip::new(tip.clone())
                                                .build(w, cx)
                                        })
                                        .child(format.badge())
                                        .child(div().flex_1().truncate().child(label))
                                        .on_click(cx.listener(move |app, _, w, cx| {
                                            app.handle(Command::File(i), w, cx)
                                        }))
                                        .on_mouse_down(
                                            MouseButton::Right,
                                            cx.listener(move |app, _, w, cx| {
                                                app.handle(Command::RevealFile(i), w, cx)
                                            }),
                                        ),
                                )
                                .when(format == Format::Latex, |r| {
                                    r.child(
                                        div()
                                            .id(("master", i))
                                            .cursor_pointer()
                                            .p_1()
                                            .rounded_md()
                                            .hover(move |d| d.bg(hover))
                                            .tooltip(move |w, cx| {
                                                gpui_component::tooltip::Tooltip::new(master_tip)
                                                    .build(w, cx)
                                            })
                                            .child(glyph(
                                                if pinned {
                                                    "tabler/star"
                                                } else {
                                                    "tabler/star-off"
                                                },
                                                16.,
                                                if pinned { accent } else { self.icon_ink() },
                                            ))
                                            .on_click(cx.listener(move |app, _, w, cx| {
                                                app.handle(Command::Master(i), w, cx)
                                            })),
                                    )
                                }),
                        );
                    }
                } else {
                    list = list.child(empty(
                        "tabler/folder-open",
                        "选择项目目录后，点击星标指定 LaTeX 主文件。",
                    ));
                }
            }
            Tab::Issues => {
                if !self.issues.is_empty() {
                    pane = pane.child(
                        row()
                            .px_3()
                            .pt_2()
                            .pb_1()
                            .text_xs()
                            .text_color(self.muted_ink())
                            .child(format!("{} {}", self.issues.len(), self.tr("项问题")))
                            .child(spacer())
                            .child(self.icon(
                                "tabler/copy",
                                "复制问题日志",
                                Command::CopyIssues,
                                cx,
                            )),
                    );
                }
                if self.issues.is_empty() {
                    list = list.child(empty("tabler/circle-check", "暂无编译问题"));
                }
                for (i, item) in self.issues.iter().enumerate() {
                    let file = item
                        .path
                        .as_deref()
                        .and_then(Path::file_name)
                        .and_then(|s| s.to_str())
                        .unwrap_or(self.tr("当前文稿"));
                    let location = item.line.map_or(file.to_owned(), |n| {
                        format!("{file} · {} {}", self.tr("行"), n + 1)
                    });
                    let issue_color = if self.preview.is_some() {
                        rgb(0xff9500)
                    } else {
                        rgb(0xff3b30)
                    };
                    list = list.child(
                        column()
                            .id(("issue", i))
                            .bg(self.surface())
                            .p_3()
                            .mb_2()
                            .rounded(px(10.))
                            .gap_2()
                            .border_1()
                            .border_color(self.line())
                            .cursor_pointer()
                            .hover(move |d| d.bg(hover).border_color(accent))
                            .child(
                                row()
                                    .child(glyph("tabler/alert-circle", 16., issue_color))
                                    .child(
                                        div()
                                            .font_weight(FontWeight::BOLD)
                                            .child(self.tr(&item.summary).to_owned()),
                                    ),
                            )
                            .child(div().text_xs().text_color(accent).child(location))
                            .child(self.tr(&item.hint).to_owned())
                            .child(
                                div()
                                    .text_xs()
                                    .opacity(0.8)
                                    .child(self.tr(&item.detail).to_owned()),
                            )
                            .on_click(cx.listener(move |app, _, w, cx| {
                                app.handle(Command::Issue(i), w, cx)
                            })),
                    );
                }
            }
        }
        pane.child(list)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Format, Root, Workspace};
    use gpui::{AppContext, TestAppContext};
    #[gpui::test]
    fn right_click_menus_protect_the_editor_and_target_the_clicked_tab(cx: &mut TestAppContext) {
        use gpui::{point, px, size, MouseButton};
        cx.update(gpui_component::init);
        let mut workspace = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            workspace = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = workspace.unwrap();
        cx.simulate_resize(size(px(1000.), px(700.)));
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.load(None, Format::Markdown, "First".into(), w, cx);
                app.load(None, Format::Markdown, "Second document".into(), w, cx);
                app.editor.update(cx, |e, cx| e.select_bytes(0..15, w, cx));
            });
        });
        cx.run_until_parked();
        let editor = cx.debug_bounds("editor-body").unwrap();
        let pos = editor.origin + point(px(70.), px(10.));
        cx.simulate_mouse_down(pos, MouseButton::Right, Default::default());
        cx.simulate_mouse_up(pos, MouseButton::Right, Default::default());
        // The disabled definition command must not move the caret behind the menu.
        let disabled = cx.debug_bounds("popup-item-Integer(0)").unwrap();
        cx.simulate_click(disabled.center(), Default::default());
        cx.update(|_, cx| {
            assert_eq!(view.read(cx).editor.read(cx).selected_byte_range(), 0..15);
        });
        let copy = cx.debug_bounds("popup-item-Integer(4)").unwrap();
        cx.simulate_click(copy.center(), Default::default());
        cx.update(|_, cx| {
            let copied = cx.read_from_clipboard().and_then(|item| item.text());
            assert_eq!(copied.as_deref(), Some("Second document"));
        });

        let tab = cx.debug_bounds("document-tab-1").unwrap().center();
        cx.simulate_mouse_down(tab, MouseButton::Right, Default::default());
        cx.simulate_mouse_up(tab, MouseButton::Right, Default::default());
        let close = cx.debug_bounds("tab-ctx-3").unwrap();
        cx.simulate_click(close.center(), Default::default());
        cx.update(|_, cx| {
            let app = view.read(cx);
            assert!(app.tab_menu.is_none());
            assert_eq!(app.documents().count(), 1);
            assert_eq!(app.id, 2);
        });
    }

    #[gpui::test]
    fn hover_close_and_new_tab(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let mut workspace = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            workspace = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = workspace.unwrap();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.load(None, Format::Markdown, "# First".into(), w, cx);
                app.load(None, Format::Markdown, "# Second".into(), w, cx);
            })
        });
        cx.run_until_parked();
        let tab = cx.debug_bounds("document-tab-1").unwrap();
        cx.simulate_mouse_move(tab.center(), None, Default::default());
        cx.run_until_parked();
        let close = cx.debug_bounds("close-doc-1").unwrap();
        cx.simulate_mouse_move(close.center(), None, Default::default());
        cx.run_until_parked();
        assert_eq!(cx.debug_bounds("document-tab-1").unwrap(), tab);
        cx.simulate_click(close.center(), Default::default());
        cx.update(|_, cx| {
            let app = view.read(cx);
            assert_eq!(app.documents().count(), 1);
            assert_eq!(app.id, 2);
        });
        let add = cx.debug_bounds("new-tab").unwrap();
        cx.simulate_click(add.center(), Default::default());
        cx.run_until_parked();
        let menu = cx.debug_bounds("toolbar-popup").unwrap();
        assert!(menu.top() >= add.bottom());
    }
}
