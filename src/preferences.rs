mod about;
use super::*;
use crate::{
    header::glyph,
    settings::{Appearance, THEMES},
    view::{column, row, spacer},
};
pub use about::AboutDetail;
use gpui::prelude::FluentBuilder;
use gpui_component::tooltip::Tooltip;
#[derive(Clone, Copy, PartialEq)]
pub enum Category {
    Appearance,
    Editor,
    Ai,
    Markdown,
    Typst,
    Latex,
    About,
}
impl Category {
    fn info(self) -> (&'static str, &'static str) {
        match self {
            Self::Appearance => ("外观", "tabler/palette"),
            Self::Editor => ("编辑器", "tabler/letter-case"),
            Self::Ai => ("AI 写作", "tabler/sparkles"),
            Self::Markdown => ("Markdown", Format::Markdown.badge_style().0),
            Self::Typst => ("Typst", Format::Typst.badge_style().0),
            Self::Latex => ("LaTeX", Format::Latex.badge_style().0),
            Self::About => ("关于 AuroraTex", "tabler/info-circle"),
        }
    }
}
impl Workspace {
    pub fn style_settings(&self) -> &Settings {
        if self.preferences {
            &self.draft
        } else {
            &self.settings
        }
    }
    pub(crate) fn surface(&self) -> Rgba {
        rgb(if self.style_settings().dark() {
            0x252528
        } else {
            0xffffff
        })
    }
    pub(crate) fn elevated(&self) -> Rgba {
        rgb(if self.style_settings().dark() {
            0x2c2c30
        } else {
            0xffffff
        })
    }
    pub(crate) fn muted_ink(&self) -> Rgba {
        rgb(if self.style_settings().dark() {
            0x98989d
        } else {
            0x6e6e73
        })
    }
    pub(crate) fn well(&self) -> Rgba {
        rgb(if self.style_settings().dark() {
            0x1c1c1e
        } else {
            0xf2f2f5
        })
    }
    pub(crate) fn chrome_bar(&self) -> Rgba {
        rgb(if self.style_settings().dark() {
            0x202023
        } else {
            0xf6f6f8
        })
    }
    pub(crate) fn sidebar_bg(&self) -> Rgba {
        rgb(if self.style_settings().dark() {
            0x1e1e21
        } else {
            0xf5f5f7
        })
    }
    pub(crate) fn hover_fill(&self) -> Rgba {
        rgba(if self.style_settings().dark() {
            0xffffff12
        } else {
            0x0000000b
        })
    }
    pub(crate) fn active_fill(&self) -> Rgba {
        rgba(if self.style_settings().dark() {
            0xffffff1d
        } else {
            0x00000014
        })
    }
    pub(crate) fn tint(&self) -> Rgba {
        Rgba {
            a: 0.14,
            ..self.style_settings().accent()
        }
    }
    fn block(&self) -> Div {
        column()
            .flex_shrink_0()
            .rounded(px(10.))
            .border_1()
            .border_color(self.line())
            .bg(self.surface())
    }
    fn section(&self, title: &'static str, content: Div) -> Div {
        column()
            .flex_shrink_0()
            .gap_2()
            .child(
                div()
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.tr(title)),
            )
            .child(content)
    }
    fn divider(&self) -> Div {
        div()
            .mx_4()
            .h(px(1.))
            .bg(rgba(if self.style_settings().dark() {
                0xffffff10
            } else {
                0x0000000e
            }))
            .flex_shrink_0()
    }
    fn field(&self, title: &'static str, hint: &'static str) -> Div {
        row().px_4().py_3().min_h(px(56.)).gap_4().child(
            column()
                .flex_1()
                .gap_1()
                .child(div().font_weight(FontWeight::MEDIUM).child(self.tr(title)))
                .when(!hint.is_empty(), |v| {
                    v.child(
                        div()
                            .text_sm()
                            .text_color(self.muted_ink())
                            .child(self.tr(hint)),
                    )
                }),
        )
    }
    fn switch(
        &self,
        id: &'static str,
        on: bool,
        cmd: Command,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        row()
            .id(id)
            .w(px(36.))
            .h(px(20.))
            .p(px(2.))
            .flex_shrink_0()
            .rounded_full()
            .cursor_pointer()
            .bg(if on {
                self.draft.accent()
            } else if self.draft.dark() {
                rgb(0x48484a)
            } else {
                rgb(0xd1d1d6)
            })
            .when(on, |v| v.justify_end())
            .child(
                div()
                    .size(px(16.))
                    .rounded_full()
                    .bg(rgb(0xffffff))
                    .shadow_sm(),
            )
            .on_click(cx.listener(move |app, _, w, cx| app.handle(cmd, w, cx)))
    }
    fn stepper(
        &self,
        id: &'static str,
        value: String,
        minus: Command,
        plus: Command,
        cx: &Context<Self>,
    ) -> Div {
        let hover = self.hover_fill();
        let key = |index: usize, icon, cmd| {
            row()
                .id((id, index))
                .size(px(30.))
                .rounded_md()
                .justify_center()
                .cursor_pointer()
                .hover(move |v| v.bg(hover))
                .child(glyph(icon, 15., self.icon_ink()))
                .on_click(cx.listener(move |app, _, w, cx| app.handle(cmd, w, cx)))
        };
        self.joined(
            32.,
            [
                key(0, "tabler/minus", minus),
                row()
                    .id((id, 2usize))
                    .w(px(62.))
                    .justify_center()
                    .text_sm()
                    .child(value),
                key(1, "tabler/plus", plus),
            ],
        )
    }
    fn appearance_page(&self, cx: &Context<Self>) -> Div {
        let s = &self.draft;
        let hover = self.hover_fill();
        let mut schemes = Vec::new();
        for (i, (mode, title)) in [
            (Appearance::Light, "浅色"),
            (Appearance::Dark, "深色"),
            (Appearance::System, "跟随系统"),
        ]
        .into_iter()
        .enumerate()
        {
            let selected = s.appearance == mode;
            let accent = s.accent();
            let tint = self.tint();
            let mut sample = row()
                .h(px(65.))
                .gap_0()
                .rounded(px(6.))
                .overflow_hidden()
                .border_1()
                .border_color(self.line());
            for &dark in match mode {
                Appearance::Light => &[false][..],
                Appearance::Dark => &[true][..],
                Appearance::System => &[false, true][..],
            } {
                let (side, body, stroke) = if dark {
                    (0x1e1e21, 0x28282c, 0x525258)
                } else {
                    (0xf2f2f5, 0xffffff, 0xd1d1d6)
                };
                let mut palette = s.clone();
                palette.appearance = if dark {
                    Appearance::Dark
                } else {
                    Appearance::Light
                };
                sample = sample.child(
                    row()
                        .relative()
                        .gap_0()
                        .h_full()
                        .flex_1()
                        .bg(rgb(body))
                        .child(
                            column()
                                .h_full()
                                .w(relative(0.26))
                                .bg(rgb(side))
                                .p_1()
                                .gap_1()
                                .pt(px(21.))
                                .child(div().h(px(5.)).rounded_full().bg(palette.accent()))
                                .child(div().h(px(3.)).rounded_full().bg(rgb(stroke))),
                        )
                        .child(
                            column()
                                .flex_1()
                                .px_2()
                                .gap(px(6.))
                                .child(
                                    div()
                                        .h(px(5.))
                                        .w(relative(0.48))
                                        .rounded_full()
                                        .bg(rgb(stroke)),
                                )
                                .child(div().h(px(3.)).rounded_full().bg(rgb(stroke)))
                                .child(
                                    div()
                                        .h(px(3.))
                                        .rounded_full()
                                        .w(relative(0.75))
                                        .bg(rgb(stroke)),
                                ),
                        )
                        .child(
                            row()
                                .absolute()
                                .top_0()
                                .left_0()
                                .right_0()
                                .h(px(12.))
                                .px_1()
                                .gap(px(3.))
                                .bg(palette.caption().background())
                                .child(div().size(px(4.)).rounded_full().bg(rgb(0xff5f56)))
                                .child(div().size(px(4.)).rounded_full().bg(rgb(0xffbd2e)))
                                .child(div().size(px(4.)).rounded_full().bg(rgb(0x27c93f)))
                                .child(spacer())
                                .child(
                                    div()
                                        .w(px(10.))
                                        .h(px(5.))
                                        .rounded_sm()
                                        .bg(palette.header_accent()),
                                ),
                        ),
                );
            }
            schemes.push(
                column()
                    .id(("appearance", i))
                    .debug_selector(move || format!("mode-{i}").into())
                    .gap_2()
                    .p(px(9.))
                    .cursor_pointer()
                    .bg(self.surface())
                    .when_else(
                        selected,
                        |v| v.bg(self.surface().blend(tint)),
                        |v| v.hover(move |v| v.bg(hover)),
                    )
                    .child(sample)
                    .child(
                        row()
                            .px_1()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .child(self.tr(title))
                            .child(spacer())
                            .when(selected, |v| {
                                v.child(glyph("tabler/circle-check", 17., accent))
                            }),
                    )
                    .on_click(cx.listener(move |app, _, w, cx| {
                        app.handle(Command::Appearance(mode), w, cx)
                    })),
            );
        }
        let mut colors = Vec::new();
        for (i, &(title, color)) in THEMES.iter().enumerate() {
            let label = self.tr(title);
            let selected = s.theme == i;
            colors.push(
                row()
                    .id(("swatch", i))
                    .debug_selector(move || format!("swatch-{i}").into())
                    .w(px(33.))
                    .justify_center()
                    .cursor_pointer()
                    .when_else(
                        selected,
                        |v| v.bg(self.tint()),
                        |v| v.hover(move |v| v.bg(hover)),
                    )
                    .tooltip(move |w, cx| Tooltip::new(label).build(w, cx))
                    .child(
                        row()
                            .size(px(20.))
                            .rounded_full()
                            .bg(rgb(color))
                            .justify_center()
                            .when(selected, |v| {
                                v.child(glyph("tabler/check", 14., rgb(0xffffff)))
                            }),
                    )
                    .on_click(
                        cx.listener(move |app, _, w, cx| app.handle(Command::Theme(i), w, cx)),
                    ),
            );
        }
        column()
            .gap_5()
            .flex_shrink_0()
            .child(self.section("外观模式", self.choice_grid(3, schemes.into_iter())))
            .child(
                self.block()
                    .child(
                        self.field("强调色", THEMES[s.theme].0)
                            .child(self.joined(34., colors)),
                    )
                    .child(self.divider())
                    .child(
                        row()
                            .px_4()
                            .py_3()
                            .child(glyph("tabler/world", 18., self.muted_ink()))
                            .child(self.tr("界面语言"))
                            .child(spacer())
                            .child(self.segments(
                                "language",
                                [
                                    ("简体中文", Command::Language(false)),
                                    ("English", Command::Language(true)),
                                ],
                                s.english,
                                cx,
                            )),
                    ),
            )
            .child(self.section("界面字体", self.font_row(Family::Ui, cx)))
    }
    fn font_row(&self, f: Family, cx: &Context<Self>) -> Div {
        let s = &self.draft;
        let (font, size, unit) = match f {
            Family::Ui => (&s.ui, s.ui_size, "px"),
            Family::Editor => (&s.editor, s.editor_size, "px"),
            Family::Latin => (&s.markdown_latin, s.markdown_size, "pt"),
            Family::Markdown => (&s.markdown, s.markdown_size, "pt"),
        };
        let md = matches!(f, Family::Markdown | Family::Latin);
        let default_label = match f {
            Family::Editor => "系统等宽字体",
            Family::Ui => "默认字体",
            Family::Markdown | Family::Latin => "跟随模板",
        };
        let id = f as usize;
        let open = self.font_list == Some(f);
        let dropdown = row()
            .id(("family", id))
            .flex_1()
            .min_w_0()
            .justify_between()
            .px_3()
            .h(px(32.))
            .border_1()
            .rounded(px(8.))
            .border_color(if open { s.accent() } else { self.line() })
            .bg(self.elevated())
            .cursor_pointer()
            .on_click(cx.listener(move |app, _, w, cx| app.handle(Command::FontList(f), w, cx)))
            .child(div().flex_1().truncate().child(if font.is_empty() {
                self.tr(default_label).to_owned()
            } else {
                font.clone()
            }))
            .child(glyph(
                if open {
                    "tabler/chevron-up"
                } else {
                    "tabler/chevron-down"
                },
                16.,
                self.icon_ink(),
            ));
        let mut block = self.block().p_4().gap_2().child(
            row()
                .gap_3()
                .when(md, |v| {
                    v.child(div().w(px(104.)).text_size(px(13.)).child(self.tr(
                        if f == Family::Latin {
                            "西文字体"
                        } else {
                            "中文字体"
                        },
                    )))
                })
                .child(dropdown)
                .when(f != Family::Latin, |v| {
                    v.child(self.stepper(
                        "font-size",
                        format!("{size} {unit}"),
                        Command::Size(f, -1),
                        Command::Size(f, 1),
                        cx,
                    ))
                }),
        );
        if open {
            let mut list = div()
                .id(("fonts", id))
                .debug_selector(|| "font-list".into())
                .h(px(186.))
                .flex_shrink_0()
                .overflow_y_scroll()
                // GPUI scrolls the list first, then bubbles the same wheel event to settings.
                .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
                .bg(self.elevated())
                .border_1()
                .border_color(self.line())
                .rounded(px(8.))
                .shadow_md()
                .p_1();
            let hover = self.hover_fill();
            for (i, name) in self.fonts.iter().enumerate() {
                let accent = s.accent();
                list =
                    list.child(
                        row()
                            .id(("font", i))
                            .when(i == 1, |v| v.debug_selector(|| "first-font".into()))
                            .cursor_pointer()
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .when(font == name, |v| {
                                v.text_color(accent).font_weight(FontWeight::BOLD)
                            })
                            .hover(move |v| v.bg(hover))
                            .child(if i == 0 {
                                self.tr(default_label).to_owned()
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
        if md {
            return block;
        }
        let sample = if f == Family::Ui {
            "AuroraTex   ·   Aa Bb Cc   0123456789"
        } else {
            "x = (a + b) / 2    { α, β, γ }   0 O 1 l"
        };
        block.child(
            div()
                .rounded_md()
                .bg(self.well())
                .px_4()
                .py_3()
                .text_size(px(size as f32))
                .line_height(px(size as f32 * 1.55))
                .when(!font.is_empty(), |v| v.font_family(font.clone()))
                .when(font.is_empty() && f == Family::Editor, |v| {
                    v.font_family(gpui_component::Theme::global(cx).mono_font_family.clone())
                })
                .child(if s.english {
                    sample.to_string()
                } else {
                    format!("极光   {sample}")
                }),
        )
    }
    fn editor_page(&self, cx: &Context<Self>) -> Div {
        let s = &self.draft;
        let mut controls = self.block();
        for (id, label, hint, enabled, cmd) in [
            ("lines", "显示行号", "", s.line_numbers, Command::Lines),
            (
                "wrap",
                "自动换行",
                "仅调整显示，保留文件中的换行。",
                s.wrap,
                Command::Wrap,
            ),
            ("guides", "缩进参考线", "", s.guides, Command::Guides),
            (
                "sync",
                "同步滚动",
                "在编辑器与预览之间双向跟随阅读位置。",
                s.linked_scroll,
                Command::LinkedScroll,
            ),
        ] {
            controls = controls
                .child(
                    self.field(label, hint)
                        .child(self.switch(id, enabled, cmd, cx)),
                )
                .child(self.divider());
        }
        controls = controls.child(
            self.field("Tab 空格数", "")
                .child(glyph("tabler/indent-increase", 18., self.muted_ink()))
                .child(self.stepper(
                    "spaces",
                    s.spaces.to_string(),
                    Command::Spaces(-1),
                    Command::Spaces(1),
                    cx,
                )),
        );
        column()
            .gap_5()
            .flex_shrink_0()
            .child(self.section("编辑器字体", self.font_row(Family::Editor, cx)))
            .child(
                self.section(
                    "保存与恢复",
                    self.block()
                        .child(
                            self.field(
                                "自动保存",
                                "每 5 秒备份修改中的草稿，未命名文稿只保存草稿。",
                            )
                            .child(self.switch(
                                "autosave",
                                s.autosave,
                                Command::Autosave,
                                cx,
                            )),
                        )
                        .when(s.autosave, |v| {
                            v.child(self.divider()).child(
                                self.field("保存间隔", "可设为 1–3600 秒。")
                                    .child(div().w(px(82.)).child(Input::new(&self.interval_input)))
                                    .child(self.tr("秒")),
                            )
                        }),
                ),
            )
            .child(self.section("编辑行为", controls))
    }
    fn path_field(&self, label: &'static str, path: &Path, cx: &Context<Self>) -> Div {
        let value = path.display().to_string();
        let tip = format!("{}   ·   {}", self.tr("复制路径"), value);
        let hover = self.hover_fill();
        row()
            .gap_3()
            .child(
                div()
                    .text_sm()
                    .text_color(self.muted_ink())
                    .child(self.tr(label)),
            )
            .child(
                row()
                    .id(SharedString::from(format!("{label}-{value}")))
                    .min_w_0()
                    .flex_1()
                    .h(px(32.))
                    .px_2()
                    .rounded_md()
                    .bg(self.well())
                    .cursor_pointer()
                    .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
                    .hover(move |v| v.bg(hover))
                    .child(div().flex_1().truncate().text_sm().child(value.clone()))
                    .child(glyph("tabler/copy", 15., self.muted_ink()))
                    .on_click(cx.listener(move |app, _, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
                        app.settings_notice = Some("路径已复制".into());
                        cx.notify();
                    })),
            )
    }
    fn tag(&self, text: String) -> Div {
        div()
            .px_2()
            .py(px(3.))
            .rounded(px(5.))
            .bg(self.well())
            .text_color(self.icon_ink())
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .child(text)
    }
    fn typst_page(&self, cx: &Context<Self>) -> Div {
        let external = self.draft.typst_cli.is_some();
        let system_command = if self.typst_version.is_empty() {
            Command::BrowseTypst
        } else {
            Command::Typst(true)
        };
        let mut engines = self
            .block()
            .child(self.field("排版引擎", "").child(self.segments(
                "typst-engine",
                [("内置", Command::Typst(false)), ("系统", system_command)],
                external,
                cx,
            )));
        for (system, icon, title, version, description) in [
            (
                false,
                "tabler/package",
                "内置 Typst",
                system_typst::bundled_version(),
                "随 AuroraTex 安装，可离线排版。",
            ),
            (
                true,
                "tabler/device-desktop",
                "系统 Typst",
                self.typst_version.clone(),
                if self.typst_version.is_empty() {
                    "未检测到系统 Typst"
                } else {
                    "使用本机安装的 Typst 命令行程序。"
                },
            ),
        ] {
            let ink = if external == system {
                self.draft.header_accent()
            } else {
                self.muted_ink()
            };
            let detail = row()
                .p_4()
                .gap_3()
                .child(
                    row()
                        .size(px(38.))
                        .rounded_lg()
                        .bg(self.well())
                        .justify_center()
                        .child(glyph(icon, 21., ink)),
                )
                .child(
                    column()
                        .flex_1()
                        .gap_1()
                        .child(
                            row()
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(self.tr(title)),
                                )
                                .when(!version.is_empty(), |v| {
                                    v.child(self.tag(format!("v{version}")))
                                }),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(self.muted_ink())
                                .child(self.tr(description)),
                        ),
                )
                .when(system, |v| {
                    v.child(self.button("browse", "选择程序", Command::BrowseTypst, false, cx))
                });
            engines = engines.child(self.divider()).child(detail);
        }
        engines.when_some(self.typst_path.as_deref(), |v, path| {
            v.child(
                div()
                    .px_4()
                    .pb_4()
                    .child(self.path_field("程序路径", path, cx)),
            )
        })
    }
    fn latex_page(&self, cx: &Context<Self>) -> Div {
        let s = &self.draft;
        let build = self
            .block()
            .child(self.field("编译模式", "").child(self.segments(
                "mode",
                [
                    ("手动", Command::Mode(false)),
                    ("自动", Command::Mode(true)),
                ],
                s.latex_auto,
                cx,
            )))
            .child(self.divider())
            .child(
                self.field("自动编译延迟", "停止编辑后等待 1–3600 秒。")
                    .child(div().w(px(82.)).child(Input::new(&self.delay_input)))
                    .child(self.tr("秒")),
            );
        let mut installs = column().gap_3();
        if self.distributions.is_empty() {
            installs = installs.child(
                self.block()
                    .p_4()
                    .gap_2()
                    .child(self.tr("未检测到 LaTeX 发行版"))
                    .child(
                        div()
                            .text_sm()
                            .text_color(self.muted_ink())
                            .child(self.tr("请安装 TeX Live、MacTeX 或 MiKTeX")),
                    ),
            );
        }
        for (root, bin, engines) in &self.distributions {
            let path = root.to_string_lossy().to_lowercase();
            let title = if path.contains("texlive") {
                let year = root.file_name().unwrap_or_default().to_string_lossy();
                if year.len() == 4 && year.parse::<u16>().is_ok() {
                    format!("TeX Live {year}")
                } else {
                    "TeX Live".into()
                }
            } else if path.contains("miktex") {
                "MiKTeX".into()
            } else {
                "TeX".into()
            };
            let mut tags = row().flex_wrap().gap_1();
            for name in engines {
                tags = tags.child(self.tag(name.to_string()));
            }
            installs = installs.child(
                self.block()
                    .p_4()
                    .gap_3()
                    .child(
                        row()
                            .flex_wrap()
                            .child(glyph(
                                "tabler/circle-check",
                                19.,
                                rgb(if s.dark() { 0x72d5ad } else { 0x208465 }),
                            ))
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                            .child(spacer())
                            .child(tags),
                    )
                    .child(self.path_field("安装路径", root, cx))
                    .child(self.path_field("程序路径", bin, cx)),
            );
        }
        column()
            .flex_shrink_0()
            .gap_5()
            .child(self.section("编译", build))
            .child(self.section("LaTeX 发行版", installs))
            .child(
                self.section(
                    "参考文献",
                    self.block()
                        .p_4()
                        .gap_3()
                        .child(
                            div()
                                .text_sm()
                                .text_color(self.muted_ink())
                                .child(self.tr("根据编译生成的 .aux 或 .bcf 自动选择工具。")),
                        )
                        .children(
                            [("BibTeX", "bibtex"), ("Biber", "biber")].map(|(name, exe)| {
                                if let Some(path) = engine::find(exe) {
                                    self.path_field(name, &path, cx)
                                } else {
                                    row().child(name).child(spacer()).child(self.tr("未检测到"))
                                }
                            }),
                        ),
                ),
            )
    }
    fn ai_page(&self, cx: &Context<Self>) -> Div {
        use ai::Action::*;
        let enabled = self.draft.ai.enabled;
        let page = column().gap_4().flex_shrink_0().child(
            self.block().child(
                self.field(
                    "启用 AI 写作",
                    if enabled {
                        "自动查询模型列表。点击应用后即可在编辑器中使用 AI。"
                    } else {
                        "开启后将连接所选服务，自动获取模型列表。"
                    },
                )
                .child(
                    self.switch("ai-enable", enabled, Command::Ai(Enable), cx)
                        .debug_selector(|| "ai-enable".into()),
                ),
            ),
        );
        if !enabled {
            return page;
        }
        let form = self.ai_fields();
        let current = form.url.read(cx).value();
        let presets = self.preset_group(
            [
                ("Ollama", ai::OLLAMA),
                ("LM Studio", ai::LM_STUDIO),
                ("OpenAI", ai::OPENAI),
            ]
            .map(|(name, url)| {
                (
                    name,
                    Command::Ai(Preset(url)),
                    current.trim().trim_end_matches('/') == url,
                )
            }),
            cx,
        );
        let hint = |label| {
            div()
                .text_sm()
                .text_color(self.muted_ink())
                .child(self.tr(label))
        };
        let has_key = self
            .draft
            .ai
            .current()
            .has_key_for(&form.url.read(cx).value());
        let profiles = self
            .block()
            .p_4()
            .gap_2()
            .child(
                row()
                    .flex_wrap()
                    .child(div().flex_1().min_w_0().child(self.profile_choices(cx)))
                    .child(
                        self.button("ai-add", "新增配置", Command::Ai(AddProfile), false, cx)
                            .debug_selector(|| "ai-add".into())
                            .text_sm()
                            .flex_shrink_0(),
                    ),
            )
            .child(
                row()
                    .child(self.tr("配置名称"))
                    .child(div().min_w_0().flex_1().child(Input::new(&form.name)))
                    .child(
                        self.button(
                            "ai-delete",
                            if self.ai_form.confirm_delete {
                                "取消"
                            } else {
                                "删除配置"
                            },
                            Command::Ai(DeleteProfile),
                            false,
                            cx,
                        )
                        .debug_selector(|| "ai-delete".into())
                        .text_sm()
                        .flex_shrink_0(),
                    ),
            )
            .when_else(
                self.ai_form.confirm_delete,
                |v| {
                    v.child(
                        row()
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .child(hint("应用后将删除当前配置及其保存的密钥。")),
                            )
                            .child(
                                self.button(
                                    "ai-confirm-delete",
                                    "确认删除",
                                    Command::Ai(ConfirmDelete),
                                    false,
                                    cx,
                                )
                                .debug_selector(|| "ai-confirm-delete".into())
                                .text_sm()
                                .text_color(rgb(0xd45153)),
                            ),
                    )
                },
                |v| v.child(hint("点击应用保存所有配置，并使用当前选中的配置。")),
            );
        let service = self
            .block()
            .p_4()
            .gap_2()
            .child(presets)
            .child(div().mt_1().child(self.tr("服务地址")))
            .child(Input::new(&form.url))
            .child(hint("填写基础地址，例如 http://127.0.0.1:11434/v1。"))
            .child(
                row()
                    .mt_1()
                    .child("API Key")
                    .child(spacer())
                    .when(has_key, |v| {
                        v.child(
                            self.button(
                                "ai-delete-key",
                                if form.forget {
                                    "取消"
                                } else {
                                    "移除密钥"
                                },
                                Command::Ai(Forget),
                                false,
                                cx,
                            )
                            .text_sm(),
                        )
                    }),
            )
            .when(!form.forget, |v| {
                v.child(Input::new(&form.key).mask_toggle())
            })
            .child(hint(if form.forget {
                "点击应用后，将移除此地址的密钥。"
            } else {
                "本机可留空。密钥按配置和地址保存在系统钥匙串中，留空保留原密钥。"
            }))
            .child(self.connection_controls(cx).mt_2());
        let models = self
            .block()
            .p_4()
            .gap_2()
            .child(self.model_picker(cx))
            .child(hint("选择支持对话的模型，也可手动填写模型 ID。"))
            .child(hint("测试连接仅查询模型列表，不发送文稿或生成内容。"));
        page.child(self.section("API 配置", profiles))
            .child(self.section("OpenAI 兼容服务", service))
            .child(self.section("模型名称", models))
    }

    pub fn settings_panel(&self, cx: &Context<Self>) -> impl IntoElement {
        let s = &self.draft;
        let mut nav = column()
            .debug_selector(|| "pref-nav".into())
            .w(px(208.))
            .flex_shrink_0()
            .h_full()
            .p_4()
            .gap_1()
            .bg(self.sidebar_bg())
            .border_r_1()
            .border_color(self.line());
        for (i, cat) in [
            Category::Appearance,
            Category::Editor,
            Category::Ai,
            Category::Markdown,
            Category::Typst,
            Category::Latex,
            Category::About,
        ]
        .into_iter()
        .enumerate()
        {
            let (label, icon) = cat.info();
            if cat == Category::About {
                nav = nav.child(div().h(px(1.)).my_2().bg(self.line()));
            }
            if i == 0 || cat == Category::Markdown {
                nav = nav.child(
                    div()
                        .mt(px(if i == 0 { 6. } else { 22. }))
                        .mb_1()
                        .pl_3()
                        .text_xs()
                        .text_color(self.muted_ink())
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(self.tr(if i == 0 { "工作区" } else { "文档格式" })),
                );
            }
            let selected = self.category == cat;
            let tint = self.tint();
            let hover = self.hover_fill();
            let accent = s.accent();
            nav = nav.child(
                row()
                    .id(("settings-page", i))
                    .debug_selector(move || format!("nav-{i}").into())
                    .h(px(34.))
                    .gap_3()
                    .rounded(px(7.))
                    .px_3()
                    .cursor_pointer()
                    .when_else(
                        selected,
                        |v| v.bg(tint).font_weight(FontWeight::SEMIBOLD),
                        |v| v.hover(move |v| v.bg(hover)),
                    )
                    .child(glyph(
                        icon,
                        19.,
                        if selected { accent } else { self.muted_ink() },
                    ))
                    .when(cat == Category::About, |v| v.text_size(px(14.)))
                    .child(self.tr(label))
                    .on_click(
                        cx.listener(move |app, _, w, cx| app.handle(Command::Category(cat), w, cx)),
                    ),
            );
        }
        let page = match self.category {
            Category::Appearance => self.appearance_page(cx),
            Category::Editor => self.editor_page(cx),
            Category::Ai => self.ai_page(cx),
            Category::Markdown => self.markdown_page(cx),
            Category::Typst => self.typst_page(cx),
            Category::Latex => self.latex_page(cx),
            Category::About => self.about_page(cx),
        };
        let content = column()
            .debug_selector(|| "pref-detail".into())
            .w_full()
            .max_w(px(784.))
            .flex_shrink_0()
            .px(px(32.))
            .py(px(26.))
            .gap_5()
            .child(
                div()
                    .text_size(px(24.))
                    .font_weight(FontWeight::BOLD)
                    .child(self.tr(self.category.info().0)),
            )
            .child(page);
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .track_focus(&self.settings_focus)
            .id("settings-panel")
            .relative()
            .on_key_down(cx.listener(|app, e: &KeyDownEvent, w, cx| {
                if e.keystroke.key == "escape" {
                    if app.close_models()
                        || app.about_detail.take().is_some()
                        || app.font_list.take().is_some()
                    {
                        cx.notify();
                    } else {
                        app.handle(Command::Preferences, w, cx);
                    }
                    cx.stop_propagation();
                }
            }))
            .child(nav)
            .child(
                column()
                    .id(("pref-scroll", self.category as usize))
                    .when(self.category == Category::Ai, |v| {
                        v.track_scroll(&self.ai_form.scroll)
                    })
                    .flex_1()
                    .items_center()
                    .h_full()
                    .overflow_y_scroll()
                    .child(content),
            )
            .when_some(self.about_detail, |v, d| v.child(self.about_overlay(d, cx)))
    }
}

#[cfg(test)]
mod tests {
    use super::{AboutDetail, Category};
    use crate::{settings::Appearance, Command, Root, Workspace};
    use gpui::{px, size, AppContext, TestAppContext};

    #[gpui::test]
    fn preferences_layout_and_cancel(cx: &mut TestAppContext) {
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
                app.settings.appearance = Appearance::Light;
                app.handle(Command::Preferences, w, cx);
                app.handle(Command::Language(true), w, cx);
                app.draft.ui_size = 18;
            })
        });
        cx.run_until_parked();
        let nav = cx.debug_bounds("pref-nav").unwrap();
        let detail = cx.debug_bounds("pref-detail").unwrap();
        assert!(
            nav.right() <= detail.left() && detail.right() <= px(940.),
            "{nav:?} {detail:?}"
        );
        let dark = cx.debug_bounds("mode-1").unwrap();
        assert_eq!(cx.debug_bounds("mode-0").unwrap().right(), dark.left());
        assert_eq!(dark.right(), cx.debug_bounds("mode-2").unwrap().left());
        let swatch = cx.debug_bounds("swatch-1").unwrap();
        assert_eq!(cx.debug_bounds("swatch-0").unwrap().right(), swatch.left());
        cx.simulate_click(swatch.center(), Default::default());
        cx.update(|_, cx| assert_eq!(view.read(cx).draft.theme, 1));
        assert!(
            dark.size.width > px(120.) && dark.size.height > px(72.),
            "{dark:?}"
        );
        cx.simulate_click(dark.center(), Default::default());
        cx.update(|_, cx| {
            let app = view.read(cx);
            assert!(app.draft.dark());
            assert!(!app.settings.dark());
            assert_eq!(app.tr("应用"), "Apply");
        });
        for (name, page) in [
            ("nav-1", Category::Editor),
            ("nav-2", Category::Ai),
            ("nav-3", Category::Markdown),
            ("nav-4", Category::Typst),
            ("nav-5", Category::Latex),
            ("nav-6", Category::About),
        ] {
            let target = cx.debug_bounds(name).unwrap().center();
            cx.simulate_click(target, Default::default());
            cx.update(|_, cx| assert!(view.read(cx).category == page));
            if page == Category::Markdown {
                cx.run_until_parked();
                let frame = cx.debug_bounds("markdown-specimen").unwrap();
                let sample = cx.debug_bounds("specimen-text").unwrap();
                let card = cx.debug_bounds("md-style-1").unwrap();
                assert!(card.size.width > px(150.));
                assert_eq!(cx.debug_bounds("md-style-0").unwrap().right(), card.left());
                assert_eq!(card.bottom(), cx.debug_bounds("md-style-4").unwrap().top());
                cx.simulate_click(card.center(), Default::default());
                cx.update(|_, cx| {
                    let app = view.read(cx);
                    assert_eq!(
                        app.draft.markdown_template,
                        crate::markdown::Template::Clear
                    );
                });
                assert!(
                    sample.size.height > px(20.)
                        && sample.right() < frame.right()
                        && sample.bottom() < frame.bottom(),
                    "{sample:?} {frame:?}"
                );
            }
        }
        let wechat = cx.debug_bounds("wechat").unwrap();
        let alipay = cx.debug_bounds("alipay").unwrap();
        assert!(
            wechat.right() <= alipay.left() && alipay.right() <= detail.right(),
            "{wechat:?} {alipay:?} {detail:?}"
        );
        for (id, expected) in [
            ("wechat", AboutDetail::WeChat),
            ("alipay", AboutDetail::Alipay),
            ("view-license", AboutDetail::License),
        ] {
            let target = cx.debug_bounds(id).unwrap().center();
            cx.simulate_click(target, Default::default());
            cx.update(|_, cx| {
                assert!(
                    view.read(cx).about_detail == Some(expected),
                    "{id} {target:?}"
                )
            });
            let modal = cx.debug_bounds("about-overlay").unwrap();
            assert!(
                modal.top() >= px(42.)
                    && modal.bottom() <= px(580.)
                    && modal.size.height > px(360.),
                "{modal:?}"
            );
            cx.simulate_keystrokes("escape");
            cx.update(|_, cx| {
                assert!(view.read(cx).preferences && view.read(cx).about_detail.is_none())
            });
        }
        cx.simulate_keystrokes("escape");
        cx.update(|_, cx| {
            assert!(!view.read(cx).preferences);
            assert!(!view.read(cx).settings.dark());
        });
    }
    #[gpui::test]
    fn typst_engine_buttons_switch_only_the_draft(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        let path = std::path::PathBuf::from("example/typst");
        cx.simulate_resize(size(px(940.), px(580.)));
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.settings.typst_cli = None;
                app.handle(Command::Preferences, w, cx);
                app.typst_path = Some(path.clone());
                app.typst_version = "0.14.0".into();
                app.handle(Command::Category(Category::Typst), w, cx);
            })
        });
        cx.run_until_parked();
        let builtin = cx.debug_bounds("typst-engine-0").unwrap();
        let system = cx.debug_bounds("typst-engine-1").unwrap();
        assert_eq!(builtin.right(), system.left());
        for (button, expected) in [(system, Some(path)), (builtin, None)] {
            cx.simulate_click(button.center(), Default::default());
            cx.run_until_parked();
            cx.update(|_, cx| {
                let app = view.read(cx);
                assert_eq!(app.draft.typst_cli, expected);
                assert!(app.settings.typst_cli.is_none());
            });
        }
    }

    #[gpui::test]
    fn font_wheel_stays_inside_list(cx: &mut TestAppContext) {
        use crate::Family;
        use gpui::{point, ScrollDelta, ScrollWheelEvent};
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
                app.fonts = (0..100).map(|i| format!("Font {i}")).collect();
                app.fonts[0].clear();
                app.handle(Command::Preferences, w, cx);
                app.handle(Command::Category(Category::Editor), w, cx);
                app.handle(Command::FontList(Family::Editor), w, cx);
            })
        });
        cx.run_until_parked();
        let list = cx.debug_bounds("font-list").unwrap();
        let first = cx.debug_bounds("first-font").unwrap();
        let wheel = |position, y| ScrollWheelEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(y))),
            ..Default::default()
        };
        cx.simulate_event(wheel(list.center(), -20.));
        assert_eq!(cx.debug_bounds("font-list"), Some(list));
        assert!(cx.debug_bounds("first-font").unwrap().top() < first.top());
        for delta in [-9000., -80., 9000., 80.] {
            cx.simulate_event(wheel(list.center(), delta));
            assert_eq!(cx.debug_bounds("font-list"), Some(list));
        }
        assert_eq!(cx.debug_bounds("first-font"), Some(first));
        cx.simulate_event(wheel(point(list.center().x, list.top() - px(20.)), -30.));
        assert!(cx.debug_bounds("font-list").unwrap().top() < list.top());
    }
}

impl Workspace {
    fn markdown_page(&self, cx: &Context<Self>) -> Div {
        let s = &self.draft;
        let accent = s.header_accent();
        let gallery = column()
            .gap_2()
            .child(
                self.choice_grid(
                    3,
                    markdown::Template::ALL
                        .into_iter()
                        .enumerate()
                        .map(|(i, t)| {
                            let selected = t == s.markdown_template;
                            let hover = self.hover_fill();
                            column()
                                .id(("style-card", i))
                                .debug_selector(move || format!("md-style-{i}").into())
                                .overflow_hidden()
                                .bg(self.surface())
                                .cursor_pointer()
                                .when_else(
                                    selected,
                                    |v| v.bg(self.surface().blend(self.tint())),
                                    |v| v.hover(move |v| v.bg(hover)),
                                )
                                .child(
                                    row()
                                        .justify_center()
                                        .bg(rgb(0xffffff))
                                        .mx_2()
                                        .mt_2()
                                        .rounded(px(5.))
                                        .h(px(78.))
                                        .overflow_hidden()
                                        .child(
                                            img(t.thumbnail())
                                                .object_fit(ObjectFit::Contain)
                                                .size_full(),
                                        ),
                                )
                                .child(
                                    row()
                                        .px_3()
                                        .pt_1()
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(self.tr(t.name()))
                                        .child(spacer())
                                        .when(selected, |v| {
                                            v.child(glyph("tabler/check", 16., accent))
                                        }),
                                )
                                .child(
                                    div()
                                        .px_3()
                                        .pb_2()
                                        .text_size(px(12.))
                                        .text_color(self.muted_ink())
                                        .truncate()
                                        .child(self.tr(t.description())),
                                )
                                .on_click(cx.listener(move |app, _, w, cx| {
                                    app.handle(Command::MarkdownTemplate(t), w, cx)
                                }))
                        }),
                ),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(self.muted_ink())
                    .child(self.tr("选择模板将恢复该模板的中西文字体，保留字号。")),
            );
        let style = markdown::Style::new(s, &self.fonts);
        column()
            .gap_4()
            .flex_shrink_0()
            .child(self.section("排版模板", gallery))
            .child(
                column()
                    .debug_selector(|| "markdown-specimen".into())
                    .flex_shrink_0()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(self.line())
                    .px_5()
                    .py_3()
                    .bg(rgb(0xffffff))
                    .child(markdown::Flow::specimen(&style)),
            )
            .child(
                self.section(
                    "正文排版",
                    column()
                        .gap_2()
                        .child(self.font_row(Family::Markdown, cx))
                        .child(self.font_row(Family::Latin, cx)),
                ),
            )
            .child(
                self.block().child(
                    self.field("纸张尺寸", "连续阅读，仅导出 PDF 时分页。")
                        .child(self.tag("A4   210 × 297 mm".into())),
                ),
            )
    }
}
