use super::*;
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
            .rounded_md()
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
    fn settings_panel(&self, cx: &Context<Self>) -> Div {
        let s = &self.settings;
        let mut panel = column()
            .size_full()
            .gap_4()
            .p_5()
            .child(
                row()
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_lg()
                            .child("外观与字体"),
                    )
                    .child(spacer())
                    .child(self.button("done", "完成", Command::Preferences, true, cx)),
            )
            .child("主题色");
        let mut colors = row().flex_wrap();
        for (i, &(name, color)) in THEMES.iter().enumerate() {
            colors = colors.child(
                row()
                    .id(("theme", i))
                    .p_1()
                    .rounded_md()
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
        panel = panel.child(colors);
        for (ui, label, font, size) in [
            (true, "界面字体", &s.ui, s.ui_size),
            (false, "编辑器字体", &s.editor, s.editor_size),
        ] {
            let id = ui as usize;
            panel = panel.child(
                row()
                    .child(label)
                    .child(self.button(
                        ("family", id),
                        if font.is_empty() {
                            "系统默认 ▾".into()
                        } else {
                            format!("{font} ▾")
                        },
                        Command::FontList(ui),
                        self.font_list == Some(ui),
                        cx,
                    ))
                    .child(spacer())
                    .child(self.button(("smaller", id), "−", Command::Size(ui, -1), false, cx))
                    .child(format!("{size} px"))
                    .child(self.button(("larger", id), "+", Command::Size(ui, 1), false, cx)),
            );
        }
        if let Some(ui) = self.font_list {
            let mut list = div().id("fonts").flex_1().min_h_0().overflow_y_scroll();
            for (i, name) in self.fonts.iter().enumerate() {
                let selected = if ui { &s.ui } else { &s.editor } == name;
                list = list.child(self.button(
                    ("font", i),
                    if i == 0 {
                        "系统默认".to_owned()
                    } else {
                        name.clone()
                    },
                    Command::Font(ui, i),
                    selected,
                    cx,
                ));
            }
            panel = panel.child(list);
        } else {
            panel = panel
                .child(div().text_color(s.accent()).child("系统 LaTeX 引擎"))
                .child(if self.engines.is_empty() {
                    "未检测到 TeX 发行版".to_string()
                } else {
                    self.engines.clone()
                })
                .child("Typst 和 Markdown 使用内置排版引擎。");
        }
        panel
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
        let toolbar = row()
            .h(px(56.))
            .px_4()
            .bg(rgb(card))
            .border_b_1()
            .border_color(rgb(line))
            .child(
                div()
                    .text_color(s.accent())
                    .font_weight(FontWeight::BOLD)
                    .text_lg()
                    .child("AuroraTex"),
            )
            .child(button("new", "新建 ▾", Command::NewMenu, self.new_menu))
            .child(button("open", "打开", Command::Open, false))
            .child(button("save", "保存", Command::Save(false), false))
            .child(button("as", "另存为", Command::Save(true), false))
            .child(spacer())
            .child(button(
                "build",
                if self.busy {
                    "排版中…"
                } else {
                    "编译预览"
                },
                Command::Build,
                true,
            ))
            .child(button("export", "导出 PDF", Command::Export, false))
            .child(button(
                "settings",
                "设置",
                Command::Preferences,
                self.preferences,
            ));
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
            .child("预览")
            .child(spacer())
            .child(button("prev", "‹", Command::Page(-1), false))
            .child(format!("{} / {count}", (self.page + 1).min(count)))
            .child(button("next", "›", Command::Page(1), false))
            .child(button("minus", "−", Command::Zoom(-10), false))
            .child(format!("{}%", self.zoom))
            .child(button("plus", "+", Command::Zoom(10), false));
        let mut paper = div().id("paper").flex_1().min_h_0().overflow_scroll().p_4();
        if let Some(image) = &self.image {
            let width = (f32::from(w.viewport_size().width) * 0.5 - 36.) * self.zoom as f32 / 100.;
            paper = paper.child(
                div()
                    .w(px(width))
                    .shadow_md()
                    .child(img(image.clone()).w_full()),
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
