use super::*;
use crate::header::{glyph, Chrome};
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
    pub(crate) fn section_icon(&self, path: &'static str) -> Div {
        row()
            .size(px(26.))
            .rounded(px(8.))
            .justify_center()
            .flex_shrink_0()
            .bg(self.tint())
            .child(glyph(path, 16., self.style_settings().header_accent()))
    }
    pub(crate) fn button(
        &self,
        id: impl Into<ElementId>,
        label: &'static str,
        cmd: Command,
        active: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let fill = self.style_settings().header_accent();
        let hover = self.hover_fill();
        let dark = self.style_settings().dark();
        row()
            .id(id)
            .px_2()
            .py_1()
            .rounded(px(9.))
            .border_1()
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .whitespace_nowrap()
            .when_else(
                active,
                |b| {
                    b.px_3()
                        .bg(fill)
                        .border_color(fill)
                        .text_color(rgb(if dark { 0x182534 } else { 0xffffff }))
                },
                |b| {
                    b.bg(self.elevated())
                        .border_color(self.line())
                        .shadow_xs()
                        .text_color(self.icon_ink())
                },
            )
            .hover(move |b| {
                if active {
                    b.bg(fill.blend(rgba(0xffffff18)))
                } else {
                    b.bg(hover)
                }
            })
            .child(self.tr(label))
            .on_click(cx.listener(move |s, _, w, cx| s.handle(cmd, w, cx)))
    }
    pub(crate) fn line(&self) -> Rgba {
        rgb(if self.style_settings().dark() {
            0x36363a
        } else {
            0xe2e2e7
        })
    }
    pub(crate) fn icon(
        &self,
        path: &'static str,
        tip: &'static str,
        cmd: Command,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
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
                (self.format != Format::Markdown && self.images.is_empty())
                    || if d < 0 {
                        self.zoom <= 50
                    } else {
                        self.zoom >= 220
                    }
            }
            Command::Export if self.format == Format::Markdown => self.exporting,
            Command::Export | Command::OpenExternalPdf => {
                self.format != Format::Markdown && self.preview.is_none()
            }
            Command::FitPage => self.images.is_empty(),
            Command::Clean => {
                self.path.is_none()
                    || self
                        .documents()
                        .any(|d| d.busy && d.format == Format::Latex)
            }
            Command::SwapPanes => !self.panels[1] || !self.panels[2],
            Command::Toggle(Panel::Editor) => self.panels[1] && !self.panels[2],
            Command::Toggle(Panel::Preview) => {
                !self.assistant.open && self.panels[2] && !self.panels[1]
            }
            Command::Reveal => {
                !self.has_locations() || !self.linked.can_reveal(self.path.as_deref())
            }
            Command::Build => self.busy && self.queued,
            _ => false,
        };
        let tip = self.tr(match cmd {
            Command::Toggle(_) if disabled => "请保留编辑器或预览",
            Command::Export if self.exporting => "正在导出 PDF…",
            Command::Export if disabled => "请先编译预览",
            Command::Reveal if disabled => "当前预览没有可用的源码位置",
            Command::SwapPanes if disabled => "同时打开编辑器和预览后可交换位置",
            Command::Toggle(Panel::Sidebar) if self.panels[0] => "隐藏侧栏",
            Command::Toggle(Panel::Sidebar) => "显示侧栏",
            Command::Toggle(Panel::Editor) if self.panels[1] => "隐藏编辑器",
            Command::Toggle(Panel::Editor) => "显示编辑器",
            Command::Toggle(Panel::Preview) if self.panels[2] && !self.assistant.open => "隐藏预览",
            Command::Toggle(Panel::Preview) => "显示预览",
            _ => tip,
        });
        let active = match cmd {
            Command::Ai(ai::Action::Toggle) => self.assistant.open,
            Command::Toggle(Panel::Preview) if self.assistant.open => false,
            Command::Preferences => self.preferences,
            Command::Math => self.math_open,
            Command::InsertMenu => self.insert_open(),
            Command::CommandPalette => self.palette.is_some(),
            Command::ToggleEyeCare => self.eye_care,
            Command::Toggle(p) => self.panels[p as usize],
            Command::NewMenu => self.new_menu,
            Command::QuickSync => self.settings.linked_scroll,
            Command::Mode(_) => self.settings.latex_auto,
            Command::SwapPanes => self.nav.reversed,
            Command::Prompt(page) => self.nav.prompt.as_ref().is_some_and(|p| p.0 == page),
            Command::FocusMode => self.nav.restore.is_some(),
            _ => false,
        };
        let primary = matches!(cmd, Command::Build);
        let fill = self.style_settings().header_accent();
        let hover = self.hover_fill();
        let press = self.active_fill();
        let foreground = if primary && !disabled {
            rgb(if self.style_settings().dark() {
                0x182534
            } else {
                0xffffff
            })
        } else if active || matches!(cmd, Command::Ai(ai::Action::Toggle)) {
            fill
        } else {
            self.icon_ink()
        };
        row()
            .id(if matches!(cmd, Command::Mode(_)) {
                "compile-mode"
            } else {
                path
            })
            .debug_selector(move || match cmd {
                Command::Mode(_) => "compile-mode".into(),
                Command::Toggle(Panel::Sidebar) => "toggle-sidebar".into(),
                Command::Toggle(Panel::Editor) => "toggle-editor".into(),
                Command::Toggle(Panel::Preview) => "toggle-preview".into(),
                Command::Page(d) => format!("page-{d}").into(),
                Command::Zoom(d) => format!("zoom-{d}").into(),
                _ => format!("icon-{path}").into(),
            })
            .size(px(30.))
            .flex_shrink_0()
            .group(path)
            .rounded(px(7.))
            .justify_center()
            .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(tip).build(w, cx))
            .when(active, |b| b.bg(self.tint()).text_color(fill))
            .when(primary && !disabled, |v| {
                v.bg(fill)
                    .w(px(36.))
                    .cursor_pointer()
                    .hover(move |v| v.bg(fill.blend(rgba(0xffffff18))))
                    .active(move |v| v.bg(fill.blend(rgba(0x00000022))))
                    .on_click(cx.listener(move |app, _, w, cx| app.handle(cmd, w, cx)))
            })
            .when(!disabled && matches!(cmd, Command::Clean), |b| {
                b.cursor_pointer()
                    .hover(|v| v.bg(rgba(0xff3b301f)))
                    .active(|v| v.bg(rgba(0xff3b3033)))
                    .on_click(cx.listener(move |s, _, w, cx| s.handle(cmd, w, cx)))
            })
            .when(
                !disabled && !primary && !matches!(cmd, Command::Clean),
                |b| {
                    b.cursor_pointer()
                        .hover(move |b| b.bg(hover))
                        .active(move |b| b.bg(press))
                        .on_click(cx.listener(move |s, _, w, cx| s.handle(cmd, w, cx)))
                },
            )
            .child(
                glyph(path, 18., foreground)
                    .when(disabled && !active, |v| v.opacity(0.4))
                    .when(
                        !disabled && !primary && !matches!(cmd, Command::Clean),
                        |icon| icon.group_hover(path, move |v| v.text_color(fill)),
                    )
                    .when(
                        !disabled && !primary && matches!(cmd, Command::Clean),
                        |icon| icon.group_hover(path, |s| s.text_color(rgb(0xff3b30))),
                    ),
            )
    }
    pub fn build_state(&self) -> (&'static str, &'static str, Rgba) {
        if self.exporting {
            (
                "tabler/loader-2",
                "正在导出 PDF…",
                self.style_settings().accent(),
            )
        } else if self.format == Format::Markdown && self.issues.is_empty() {
            ("tabler/circle-check", "实时排版", rgb(0x299863))
        } else if self.busy {
            ("tabler/loader-2", "编译中", self.style_settings().accent())
        } else if self.timer.is_some() {
            ("tabler/loader-2", "等待编译", self.icon_ink())
        } else if !self.issues.is_empty() && self.has_locations() {
            ("tabler/alert-circle", "编译警告", rgb(0xcd8122))
        } else if !self.issues.is_empty() {
            ("tabler/alert-circle", "编译失败", rgb(0xd45153))
        } else if self.preview.is_some() {
            ("tabler/circle-check", "编译成功", rgb(0x299863))
        } else {
            ("tabler/info-circle", "待编译", self.icon_ink())
        }
    }
    fn build_indicator(&self, cx: &Context<Self>) -> Stateful<Div> {
        let (icon, text, color) = self.build_state();
        let mut label = self.tr(text).to_string();
        let md = self.format == Format::Markdown;
        let tip = self.tr(if md {
            "选择 Markdown 排版模板"
        } else {
            "查看编译问题"
        });
        if !self.issues.is_empty() && !self.busy {
            label.push_str(&format!(" ({})", self.issues.len()));
        }
        row()
            .id("build-indicator")
            .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(tip).build(w, cx))
            .gap_1()
            .h(px(22.))
            .px_1()
            .rounded(px(5.))
            .cursor_pointer()
            .hover(move |v| v.bg(Rgba { a: 0.1, ..color }))
            .text_color(color)
            .font_weight(FontWeight::SEMIBOLD)
            .child(glyph(icon, 16., color))
            .child(label)
            .on_click(cx.listener(move |app, _, w, cx| {
                if md {
                    app.handle(Command::Preferences, w, cx);
                    app.handle(Command::Category(preferences::Category::Markdown), w, cx);
                } else {
                    app.handle(Command::Tab(Tab::Issues), w, cx)
                }
            }))
    }
    pub(crate) fn math_panel(&self, cx: &Context<Self>) -> Div {
        use math::CATEGORIES;
        if let Some(draft) = &self.formula {
            return self.formula_panel(draft, cx);
        }
        let tint = self.tint();
        let hover = self.hover_fill();
        let press = self.active_fill();
        let ink = self.settings.header_accent();
        let tabs = row()
            .gap_1()
            .p_1()
            .rounded(px(11.))
            .bg(self.well())
            .children(CATEGORIES.iter().enumerate().map(|(i, (name, _))| {
                row()
                    .id(("math-category", i))
                    .debug_selector(move || (*name).into())
                    .flex_1()
                    .justify_center()
                    .rounded(px(8.))
                    .h(px(32.))
                    .text_size(px(13.))
                    .whitespace_nowrap()
                    .when_else(
                        i == self.math_category,
                        |v| {
                            v.bg(self.surface())
                                .text_color(ink)
                                .font_weight(FontWeight::SEMIBOLD)
                                .shadow_sm()
                        },
                        |v| {
                            v.cursor_pointer()
                                .text_color(self.icon_ink())
                                .hover(move |v| v.bg(tint))
                        },
                    )
                    .child(self.tr(name))
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.math_category = i;
                        cx.notify();
                    }))
            }));
        let mut panel = column().p_4().gap_3().child(tabs);
        let mut index = CATEGORIES[..self.math_category]
            .iter()
            .flat_map(|(_, sections)| sections.iter())
            .map(|s| s.items.len())
            .sum::<usize>();
        for group in CATEGORIES[self.math_category].1 {
            let (width, height) = match group.columns {
                3 => (196., 58.),
                4 => (144., 58.),
                5 => (112., 32.),
                _ => (24., 24.),
            };
            let mut section = column().gap_1().child(
                row()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(12.))
                    .text_color(self.muted_ink())
                    .child(self.tr(group.title))
                    .when(index == 0, |v| {
                        v.child(spacer()).child(
                            row()
                                .id("visual-math")
                                .debug_selector(|| "visual-math".into())
                                .gap_1()
                                .text_color(ink)
                                .cursor_pointer()
                                .child(self.tr("可视化公式"))
                                .child(glyph("tabler/chevron-right", 14., ink))
                                .on_click(cx.listener(|app, _, w, cx| {
                                    app.handle(Command::VisualMath, w, cx)
                                })),
                        )
                    }),
            );
            for chunk in group.items.chunks(group.columns) {
                let mut keys = row().gap(px(5.));
                for &(label, latex, typst) in chunk {
                    let i = index;
                    index += 1;
                    let tip = match self.format {
                        Format::Markdown => label,
                        Format::Typst => typst,
                        Format::Latex => latex,
                    };
                    keys = keys.child(
                        row()
                            .id(("formula-item", i))
                            .debug_selector(move || typst.into())
                            .group("formula-item")
                            .flex_1()
                            .justify_center()
                            .h(px(f32::max(36., height + 4.)))
                            .bg(self.well())
                            .border_1()
                            .border_color(self.line())
                            .rounded(px(7.))
                            .cursor_pointer()
                            .hover(move |v| v.bg(hover))
                            .active(move |v| v.bg(press))
                            .tooltip(move |w, cx| {
                                gpui_component::tooltip::Tooltip::new(tip).build(w, cx)
                            })
                            .child(
                                svg()
                                    .path(format!("math/{i}"))
                                    .flex_shrink_0()
                                    .w(px(width))
                                    .h(px(height))
                                    .text_color(self.icon_ink())
                                    .group_hover("formula-item", move |v| v.text_color(ink)),
                            )
                            .on_click(cx.listener(move |app, _, w, cx| {
                                app.handle(Command::Insert(i), w, cx)
                            })),
                    );
                }
                section = section.child(keys);
            }
            panel = panel.child(section);
        }
        panel
    }

    fn empty_workspace(&self, cx: &Context<Self>) -> Div {
        let mac = cfg!(target_os = "macos");
        let accent = self.settings.header_accent();
        let hover = self.hover_fill();
        let actions = [
            (
                "start-new",
                "tabler/file-plus",
                "新建文稿",
                if mac { "⌘N" } else { "Ctrl+N" },
                Command::NewMenu,
            ),
            (
                "start-open",
                "tabler/file-text",
                "打开文件",
                if mac { "⌘O" } else { "Ctrl+O" },
                Command::Open,
            ),
            (
                "start-folder",
                "tabler/folder-open",
                "打开文件夹",
                "",
                Command::Folder,
            ),
        ];
        let shortcuts = column()
            .w(px(272.))
            .gap_1()
            .mt_4()
            .children(actions.into_iter().map(|(id, icon, label, keys, cmd)| {
                row()
                    .id(id)
                    .debug_selector(move || id.into())
                    .px_3()
                    .h(px(42.))
                    .gap_3()
                    .rounded(px(9.))
                    .cursor_pointer()
                    .hover(move |v| v.bg(hover))
                    .child(glyph(icon, 20., accent))
                    .child(self.tr(label))
                    .child(spacer())
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(self.muted_ink())
                            .child(keys),
                    )
                    .on_click(cx.listener(move |app, _, w, cx| app.handle(cmd, w, cx)))
            }));
        row()
            .flex_1()
            .min_h_0()
            .p_3()
            .when(
                self.panels[0] && matches!(self.tab, Tab::Files | Tab::Search),
                |v| v.child(self.sidebar(cx)),
            )
            .child(
                column()
                    .debug_selector(|| "empty-workspace".into())
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .child(img(icons::app_logo()).size(px(72.)))
                    .child(
                        div()
                            .text_size(px(25.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("AuroraTex"),
                    )
                    .child(shortcuts)
                    .when(!self.empty_status.is_empty(), |v| {
                        v.child(
                            div()
                                .mt_3()
                                .max_w(px(480.))
                                .truncate()
                                .text_sm()
                                .text_color(self.muted_ink())
                                .child(self.status_text()),
                        )
                    }),
            )
    }

    fn document_panes(&self, w: &Window, cx: &Context<Self>, card: u32, muted: u32) -> Div {
        let s = self.style_settings();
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
                    .relative()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .py_3()
                    .pr_2()
                    .child(
                        div()
                            .w_full()
                            .h_full()
                            .debug_selector(|| "editor-body".into())
                            .child(editor),
                    )
                    .when_some(self.selection_format_bar(cx), |v, bar| v.child(bar)),
            );
        let controls = self.preview_controls(w, cx);
        let mut paper = div()
            .id(("paper", self.id))
            .track_scroll(&self.paper_scroll)
            .debug_selector(|| "paper-scroll".into())
            .flex_1()
            .min_h_0()
            .overflow_scroll()
            .when(self.inset() > 0., |v| v.rounded_b(px(workbench::RADIUS)))
            .px_4()
            .pb_4()
            .bg(rgb(if s.dark() { 0x161618 } else { 0xeaeaef }));
        let width = self.page_width(w);
        if self.format == Format::Markdown {
            paper = self.markdown_flow(paper, cx);
        } else if !self.images.is_empty() {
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
                        .rounded(px(2.))
                        .border_1()
                        .border_color(rgba(if s.dark() { 0xffffff12 } else { 0x00000014 }))
                        .shadow_lg()
                        .bg(rgb(0xffffff))
                        .child(
                            img(self.detail.image(self.preview.as_ref(), index, image))
                                .object_fit(ObjectFit::Fill)
                                .when(index == 0, |v| v.debug_selector(|| "page-image".into()))
                                .w(px(width))
                                .h(px(height)),
                        )
                        .when(self.eye_care && s.dark(), |v| {
                            v.child(div().absolute().inset_0().bg(rgba(0x1f191248)))
                        })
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
                    .child(glyph("tabler/file-type-pdf", 36., rgb(muted)))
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
        self.panes(source, preview, width, cx)
    }
}
impl Render for Workspace {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = self.style_settings();
        let (base, card, line, ink, muted) = if s.dark() {
            (0x1c1c1e, 0x1e1e20, 0x36363a, 0xf2f2f7, 0x98989d)
        } else {
            (0xf5f5f7, 0xffffff, 0xe2e2e7, 0x1d1d1f, 0x6e6e73)
        };
        let chrome = Chrome::current(w);
        #[cfg(test)]
        let chrome = self.test_chrome.unwrap_or(chrome);
        let divider = || {
            div()
                .h(px(14.))
                .w(px(1.))
                .bg(rgba(if s.dark() { 0xffffff1c } else { 0x00000018 }))
                .flex_shrink_0()
        };
        let toolbar = self.toolbar(chrome, w, cx);
        let radius = gpui_component::window_content_radius(w);
        column()
            .relative()
            .track_focus(&self.workspace_focus)
            .when(chrome == Chrome::Linux, |v| {
                v.on_mouse_move(cx.listener(|app, event: &MouseMoveEvent, w, _| {
                    if !event.dragging() {
                        app.header_press = None;
                        return;
                    }
                    if let Some(p) = app.header_press {
                        if (event.position.x - p.x).abs() + (event.position.y - p.y).abs() > px(4.)
                        {
                            app.header_press = None;
                            w.start_window_move();
                        }
                    }
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|app, _, _, _| app.header_press = None),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(|app, _, _, _| app.header_press = None),
                )
            })
            .size_full()
            .rounded(radius)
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
                        if let Some(doc) = &s.active {
                            s.handle(Command::CloseDoc(doc.id), w, cx);
                        }
                    }))
                    .on_action(
                        cx.listener(|s, _: &NewDocument, w, cx| s.handle(Command::NewMenu, w, cx)),
                    )
                    .on_action(cx.listener(|s, _: &Open, w, cx| s.handle(Command::Open, w, cx)))
                    .on_action(
                        cx.listener(|s, _: &Save, w, cx| s.handle(Command::Save(false), w, cx)),
                    )
                    .on_action(
                        cx.listener(|s, _: &SaveAs, w, cx| s.handle(Command::Save(true), w, cx)),
                    )
                    .on_action(cx.listener(|s, _: &Build, w, cx| s.handle(Command::Build, w, cx)))
                    .on_action(cx.listener(|s, _: &CommandPalette, w, cx| {
                        s.handle(Command::CommandPalette, w, cx)
                    }))
                    .on_action(cx.listener(|s, _: &ToggleAssistant, w, cx| {
                        s.handle(Command::Ai(ai::Action::Toggle), w, cx)
                    }))
                    .on_action(cx.listener(|s, _: &ToggleBold, w, cx| {
                        s.handle(Command::FormatInline(writing::InlineFormat::Bold), w, cx)
                    }))
                    .on_action(cx.listener(|s, _: &ToggleItalic, w, cx| {
                        s.handle(Command::FormatInline(writing::InlineFormat::Italic), w, cx)
                    }))
                    .on_action(cx.listener(|s, _: &ToggleCode, w, cx| {
                        s.handle(Command::FormatInline(writing::InlineFormat::Code), w, cx)
                    }))
                    .on_action(cx.listener(|s, _: &ToggleComment, w, cx| {
                        s.handle(Command::FormatInline(writing::InlineFormat::Comment), w, cx)
                    }))
                    .on_action(cx.listener(|s, _: &InsertMenuAction, w, cx| {
                        s.handle(Command::InsertMenu, w, cx)
                    }))
                    .on_action(cx.listener(|s, _: &InsertImageAction, w, cx| {
                        s.handle(Command::InsertImage, w, cx)
                    }))
                    .on_action(
                        cx.listener(|s, _: &ExportPdf, w, cx| s.handle(Command::Export, w, cx)),
                    )
                    .on_action(cx.listener(|s, _: &OpenExternalPdfAction, w, cx| {
                        s.handle(Command::OpenExternalPdf, w, cx)
                    }))
                    .on_action(
                        cx.listener(|s, _: &ZoomIn, w, cx| s.handle(Command::Zoom(10), w, cx)),
                    )
                    .on_action(
                        cx.listener(|s, _: &ZoomOut, w, cx| s.handle(Command::Zoom(-10), w, cx)),
                    )
                    .on_action(cx.listener(|s, _: &ResetZoomAction, w, cx| {
                        s.handle(Command::ResetZoom, w, cx)
                    }))
                    .on_action(cx.listener(|s, _: &ToggleSidebarAction, w, cx| {
                        s.handle(Command::Toggle(Panel::Sidebar), w, cx)
                    }))
                    .on_action(cx.listener(|s, _: &TogglePreviewAction, w, cx| {
                        s.handle(Command::Toggle(Panel::Preview), w, cx)
                    }))
                    .on_action(cx.listener(|s, _: &SwapPanesAction, w, cx| {
                        s.handle(Command::SwapPanes, w, cx)
                    }))
                    .on_action(
                        cx.listener(|s, _: &FitPageAction, w, cx| {
                            s.handle(Command::FitPage, w, cx)
                        }),
                    )
                    .on_action(cx.listener(
                        |s, _: &ToggleEyeCareAction, w, cx| s.handle(Command::ToggleEyeCare, w, cx),
                    ))
                },
            )
            .on_action(
                cx.listener(|s, _: &Preferences, w, cx| s.handle(Command::Preferences, w, cx)),
            )
            .child(self.header(toolbar, w))
            .when_else(
                self.preferences,
                |v| v.child(self.settings_panel(cx)),
                |v| {
                    v.when_else(
                        self.active.is_some(),
                        |v| {
                            v.when(!self.panels[1], |v| v.child(self.name_bar(cx)))
                                .child(self.document_panes(w, cx, card, muted))
                        },
                        |v| v.child(self.empty_workspace(cx)),
                    )
                    .on_mouse_move(
                        cx.listener(|app, e: &MouseMoveEvent, w, cx| app.move_divider(e, w, cx)),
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
                    .on_key_down(cx.listener(
                        |app, e: &KeyDownEvent, w, cx| {
                            if e.keystroke.key == "escape" {
                                if app.popup_open() {
                                    app.dismiss(w, cx);
                                    cx.notify();
                                } else if app.rename.is_some() {
                                    app.handle(Command::CancelName, w, cx);
                                } else if app.active.as_ref().is_some_and(|doc| doc.assistant.open)
                                {
                                    app.handle(Command::Ai(ai::Action::Toggle), w, cx);
                                }
                            }
                        },
                    ))
                },
            )
            .when_else(
                self.preferences,
                |v| {
                    v.child(
                        row()
                            .h(px(26.))
                            .rounded_b(radius)
                            .flex_shrink_0()
                            .px_4()
                            .text_size(px(11.5))
                            .text_color(rgb(muted))
                            .border_t_1()
                            .border_color(rgb(line))
                            .bg(self.chrome_bar())
                            .child(self.tr("Esc 放弃未应用的更改"))
                            .child(
                                div()
                                    .flex_1()
                                    .truncate()
                                    .text_center()
                                    .text_color(self.icon_ink())
                                    .child(
                                        self.tr(self.settings_notice.as_deref().unwrap_or(""))
                                            .to_owned(),
                                    ),
                            )
                            .child(self.tr(if cfg!(target_os = "macos") {
                                "⌘S 应用"
                            } else {
                                "Ctrl+S 应用"
                            })),
                    )
                },
                |v| {
                    if self.active.is_none() {
                        return v;
                    }
                    let hover = self.hover_fill();
                    v.child(
                        row()
                            .px_3()
                            .h(px(30.))
                            .rounded_b(radius)
                            .gap_3()
                            .bg(self.chrome_bar())
                            .border_t_1()
                            .border_color(rgb(line))
                            .text_color(rgb(muted))
                            .text_size(px(11.5))
                            .flex_shrink_0()
                            .child(self.build_indicator(cx))
                            .child(divider())
                            .when(self.review && self.dirty(cx), |v| {
                                v.child(
                                    div().text_color(rgb(0xcd8122)).child(self.tr("待手动保存")),
                                )
                            })
                            .child(div().flex_1().truncate().child(self.status_text()))
                            .child(
                                row()
                                    .id("status-format")
                                    .h(px(20.))
                                    .px_1()
                                    .rounded(px(5.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .cursor_pointer()
                                    .hover(move |v| v.bg(hover))
                                    .on_click(cx.listener(|app, e: &ClickEvent, w, cx| {
                                        match app.format {
                                            Format::Markdown => {
                                                app.handle(Command::Preferences, w, cx);
                                                app.handle(
                                                    Command::Category(
                                                        preferences::Category::Markdown,
                                                    ),
                                                    w,
                                                    cx,
                                                );
                                            }
                                            Format::Latex => {
                                                app.handle(Command::Engines(e.position().x), w, cx);
                                            }
                                            Format::Typst => {
                                                app.handle(Command::Preferences, w, cx);
                                                app.handle(
                                                    Command::Category(preferences::Category::Typst),
                                                    w,
                                                    cx,
                                                );
                                            }
                                        }
                                    }))
                                    .gap_1()
                                    .child(self.format.badge().size(px(15.)))
                                    .child(self.format.info().0),
                            )
                            .child(divider())
                            .child(
                                row()
                                    .id("position")
                                    .h(px(20.))
                                    .px_1()
                                    .rounded(px(5.))
                                    .cursor_pointer()
                                    .hover(move |v| v.bg(hover))
                                    .on_click(cx.listener(|app, _, w, cx| {
                                        app.handle(Command::Prompt(false), w, cx)
                                    }))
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
                            .child(
                                row()
                                    .id("word-stats")
                                    .h(px(20.))
                                    .px_1()
                                    .rounded(px(5.))
                                    .cursor_pointer()
                                    .hover(move |v| v.bg(hover))
                                    .on_click(cx.listener(|app, _, w, cx| {
                                        app.handle(Command::StatsPopover, w, cx)
                                    }))
                                    .child({
                                        let editor = self.editor.read(cx);
                                        let val = editor.value();
                                        let total = val.chars().count();
                                        let sel = editor.selected_byte_range();
                                        if !sel.is_empty() {
                                            if let Some(s) = val.get(sel) {
                                                format!(
                                                    "{} {}  ·  {} {}  ·  UTF-8",
                                                    self.tr("已选"),
                                                    s.chars().count(),
                                                    total,
                                                    self.tr("字符")
                                                )
                                            } else {
                                                format!("{} {}   ·   UTF-8", total, self.tr("字符"))
                                            }
                                        } else {
                                            format!("{} {}   ·   UTF-8", total, self.tr("字符"))
                                        }
                                    }),
                            ),
                    )
                },
            )
            .when(self.popup_open() && !self.preferences, |v| {
                v.child(self.overlay(w, cx))
            })
    }
}
