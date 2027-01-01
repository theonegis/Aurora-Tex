use super::*;
use crate::view::{column, row, spacer};
use gpui::prelude::FluentBuilder;
use gpui_component::{input::Position, tooltip::Tooltip, RopeExt};

// The Linux GPUI root surrounds the workspace with a shadow and a stroke.
// Pointer positions are surface-relative. All layout below is content-relative.
fn content_left(w: &Window) -> Pixels {
    gpui_component::window_content_insets(w).left
}
pub fn content_width(w: &Window) -> f32 {
    let insets = gpui_component::window_content_insets(w);
    f32::from(w.viewport_size().width - insets.left - insets.right).max(0.)
}

pub const STRIP: f32 = 46.;
pub const RADIUS: f32 = 14.;
const GUTTER: f32 = 10.;
#[derive(Clone, Copy, PartialEq)]
pub struct Location {
    document: usize,
    position: Position,
}
#[derive(Default)]
pub struct Navigation {
    past: Vec<Location>,
    future: Vec<Location>,
    pub templates: Option<Format>,
    pub publishers: Option<templates::publishers::Gallery>,
    pub new_tab: Option<Pixels>,
    pub engines: Option<(Pixels, Vec<&'static str>)>,
    pub prompt: Option<(bool, Entity<InputState>, Subscription)>,
    pub reversed: bool,
    pub restore: Option<[bool; 3]>,
    pub resizing: bool,
    ratio: Option<f32>,
}
impl Navigation {
    pub fn clear_documents(&mut self) {
        self.past.clear();
        self.future.clear();
        self.resizing = false;
    }
}
impl Workspace {
    pub fn location(&self, cx: &App) -> Location {
        Location {
            document: self.id,
            position: self.editor.read(cx).cursor_position(),
        }
    }
    pub fn remember(&mut self, before: Location, cx: &App) {
        if self.location(cx) == before || !self.documents().any(|d| d.id == before.document) {
            return;
        }
        if self.nav.past.last() != Some(&before) {
            if self.nav.past.len() >= 128 {
                self.nav.past.remove(0);
            }
            self.nav.past.push(before);
        }
        self.nav.future.clear();
    }
    pub fn can_navigate(&self, forward: bool) -> bool {
        let stack = if forward {
            &self.nav.future
        } else {
            &self.nav.past
        };
        stack
            .iter()
            .any(|p| self.documents().any(|d| d.id == p.document))
    }
    pub fn navigate(&mut self, forward: bool, w: &mut Window, cx: &mut Context<Self>) {
        let here = self.location(cx);
        while let Some(to) = if forward {
            self.nav.future.pop()
        } else {
            self.nav.past.pop()
        } {
            if !self.documents().any(|d| d.id == to.document) {
                continue;
            }
            if forward {
                self.nav.past.push(here);
            } else {
                self.nav.future.push(here);
            }
            self.panels[1] = true;
            self.select_doc(to.document, w, cx);
            self.editor.update(cx, |e, cx| {
                let last = e.text().lines_len().saturating_sub(1) as u32;
                let mut pos = to.position;
                if pos.line > last {
                    pos = Position::new(last, 0);
                }
                e.set_cursor_position(pos, w, cx);
            });
            self.status = format!(
                "已定位到第 {} 行",
                self.editor.read(cx).cursor_position().line + 1
            );
            break;
        }
    }
    pub fn focus_work_area(&self, w: &mut Window, cx: &App) {
        if let Some(doc) = self.active.as_ref().filter(|_| self.panels[1]) {
            doc.editor.read(cx).focus_handle(cx).focus(w);
        } else {
            self.workspace_focus.focus(w);
        }
    }
    pub fn toggle_focus(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.assistant.open = false;
        if let Some(layout) = self.nav.restore.take() {
            self.panels = layout;
        } else {
            self.nav.restore = Some(self.panels);
            self.panels = [false, true, false];
        }
        self.focus_work_area(w, cx);
    }
    pub fn open_prompt(&mut self, page: bool, w: &mut Window, cx: &mut Context<Self>) {
        if page && self.images.is_empty() {
            return;
        }
        let field = cx.new(|cx| {
            InputState::new(w, cx)
                .validate(|s, _| s.len() <= 9 && s.bytes().all(|b| b.is_ascii_digit()))
        });
        let sub = cx.subscribe_in(&field, w, |app, _, event: &InputEvent, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                app.handle(Command::SubmitJump, w, cx);
            }
        });
        field.read(cx).focus_handle(cx).focus(w);
        self.nav.prompt = Some((page, field, sub));
    }
    fn limit(&self, page: bool, cx: &App) -> usize {
        if page {
            self.images.len()
        } else {
            self.editor.read(cx).text().lines_len()
        }
    }
    pub fn submit_jump(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some((page, field, _)) = &self.nav.prompt else {
            return;
        };
        let limit = self.limit(*page, cx);
        let Ok(n) = field.read(cx).value().parse::<usize>() else {
            return;
        };
        if !(1..=limit).contains(&n) {
            field.read(cx).focus_handle(cx).focus(w);
            self.status = format!("{} 1–{limit}", self.tr("有效范围"));
            return;
        }
        if *page {
            self.page = n - 1;
            self.linked.go = Some(n - 1);
            self.focus_work_area(w, cx);
        } else {
            self.jump(n - 1, w, cx);
        }
        self.nav.prompt = None;
    }
    pub fn dismiss(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.nav.prompt = None;
        self.new_menu = false;
        self.nav.new_tab = None;
        self.nav.templates = None;
        self.nav.publishers = None;
        self.nav.engines = None;
        self.math_open = false;
        self.formula = None;
        self.table_picker = None;
        self.insertion = None;
        self.stats_open = false;
        self.palette = None;
        self.tab_menu = None;
        self.focus_work_area(w, cx);
    }
    pub fn popup_open(&self) -> bool {
        self.new_menu
            || self.math_open
            || self.insert_open()
            || self.stats_open
            || self.palette.is_some()
            || self.tab_menu.is_some()
            || self.nav.prompt.is_some()
            || self.nav.engines.is_some()
    }
    pub fn overlay(&self, w: &Window, cx: &Context<Self>) -> Div {
        let dark = self.style_settings().dark();
        let menu = column()
            .debug_selector(|| "toolbar-popup".into())
            .rounded(px(12.))
            .when(self.tab_menu.is_none(), |menu| menu.shadow_lg())
            .border_1()
            .border_color(rgba(if dark { 0xffffff1f } else { 0x00000018 }))
            .bg(self.elevated())
            .occlude()
            .absolute()
            .top(px(header::HEIGHT + 3.));
        let content = if self.palette.is_some() {
            let width = 520.;
            menu.left(px(((content_width(w) - width) / 2.).max(8.)))
                .top(px(header::HEIGHT + 44.))
                .w(px(width))
                .child(self.palette_panel(cx))
        } else if let Some(tab_menu) = self.tab_menu {
            let left = f32::from(tab_menu.position.x - content_left(w))
                .clamp(8., (content_width(w) - 196.).max(8.));
            let top = f32::from(tab_menu.position.y).max(header::HEIGHT);
            menu.left(px(left))
                .top(px(top))
                .child(self.tab_context_menu(tab_menu, cx))
        } else if self.stats_open {
            let width = 248.;
            let top = (f32::from(w.viewport_size().height) - 310.).max(header::HEIGHT + 8.);
            menu.left(px((content_width(w) - width - 12.).max(8.)))
                .top(px(top))
                .w(px(width))
                .child(self.stats_popover(cx))
        } else if let Some(panel) = self
            .insertion
            .as_ref()
            .map(|draft| self.object_panel(draft, cx))
            .or_else(|| {
                self.table_picker
                    .as_ref()
                    .map(|picker| self.insert_panel(picker, cx))
            })
        {
            let width = 600_f32.min(content_width(w) - 16.);
            menu.left(px(((content_width(w) - width) / 2.).max(8.)))
                .w(px(width))
                .child(
                    column()
                        .id("insert-scroll")
                        .max_h(px((f32::from(w.viewport_size().height)
                            - header::HEIGHT
                            - 20.)
                            .max(160.)))
                        .overflow_y_scroll()
                        .child(panel.flex_shrink_0()),
                )
        } else if let Some((page, field, _)) = &self.nav.prompt {
            menu.left(px((content_width(w) - 332.) / 2.))
                .w(px(332.))
                .p_4()
                .gap_3()
                .child(
                    row()
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(self.tr(if *page { "转到页" } else { "转到行" })),
                        )
                        .child(spacer())
                        .child(
                            div()
                                .text_sm()
                                .text_color(self.muted_ink())
                                .child(format!("1 – {}", self.limit(*page, cx))),
                        ),
                )
                .child(
                    row()
                        .child(div().flex_1().min_w_0().child(Input::new(field)))
                        .child(self.button("go", "跳转", Command::SubmitJump, true, cx)),
                )
        } else if let Some((x, installed)) = &self.nav.engines {
            let left = (*x - content_left(w) - px(110.))
                .clamp(px(8.), px((content_width(w) - 228.).max(8.)));
            self.engine_menu(menu.left(left).w(px(220.)), installed, cx)
        } else if self.math_open {
            menu.left(px(((content_width(w) - 694.) / 2.).max(8.)))
                .w(px(694.))
                .child(self.math_panel(cx))
        } else {
            let menu = if let Some(x) = self.nav.new_tab {
                let width = if self.nav.templates.is_some() {
                    760.
                } else {
                    194.
                };
                let left = (f32::from(x - content_left(w)) - width + 16.)
                    .clamp(8., (content_width(w) - width - 8.).max(8.));
                menu.left(px(left))
                    .top(px(header::HEIGHT + STRIP + self.inset() + 2.))
            } else {
                menu.left(px(10.))
            };
            self.new_document_menu(menu, cx)
        };
        div()
            .absolute()
            .inset_0()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .top(px(header::HEIGHT))
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|app, _, w, cx| {
                            app.dismiss(w, cx);
                            cx.notify();
                        }),
                    ),
            )
            .child(content)
    }
    // Single-pane writing keeps the full viewport. Split panes use the same
    // gutter for the outer margin, sidebar gap and draggable divider.
    pub fn inset(&self) -> f32 {
        if self.panels[0] || (self.panels[1] && (self.panels[2] || self.assistant.open)) {
            GUTTER
        } else {
            0.
        }
    }
    fn sidebar_space(&self) -> f32 {
        if self.panels[0] {
            sidebar::WIDTH + GUTTER
        } else {
            0.
        }
    }
    pub fn pane(&self, pane: Div) -> Div {
        pane.when(self.inset() > 0., |v| {
            v.rounded(px(RADIUS)).shadow(vec![
                gpui_component::box_shadow(0., 0., 0., 1., self.line().into()),
                gpui_component::box_shadow(
                    0.,
                    2.,
                    5.,
                    0.,
                    Rgba {
                        a: 0.08,
                        ..self.icon_ink()
                    }
                    .into(),
                ),
            ])
        })
    }
    pub fn source_width(&self, w: &Window) -> f32 {
        let available = self.available_width(w);
        if !self.panels[1] {
            return 0.;
        }
        if !self.panels[2] && !self.assistant.open {
            return available;
        }
        let space = available - GUTTER;
        (space * self.nav.ratio.unwrap_or(0.5))
            .clamp(285., (space - 320.).max(285.))
            .round()
    }
    fn available_width(&self, w: &Window) -> f32 {
        content_width(w) - 2. * self.inset() - self.sidebar_space()
    }
    pub fn preview_width(&self, w: &Window) -> f32 {
        self.available_width(w) - self.source_width(w) - if self.panels[1] { GUTTER } else { 0. }
    }
    pub fn move_divider(&mut self, e: &MouseMoveEvent, w: &Window, cx: &mut Context<Self>) {
        if !self.nav.resizing {
            return;
        }
        if !e.dragging() {
            self.nav.resizing = false;
            cx.notify();
            return;
        }
        let space = self.available_width(w) - GUTTER;
        let left = self.inset() + self.sidebar_space();
        let ratio = (f32::from(e.position.x - content_left(w)) - left - GUTTER / 2.) / space;
        self.nav.ratio = Some(if self.nav.reversed { 1. - ratio } else { ratio });
        cx.notify();
    }
    fn divider_bar(&self, cx: &Context<Self>) -> impl IntoElement {
        let accent = self.settings.accent();
        let line = self.line();
        let tip = self.tr("拖动调整宽度，双击恢复等分");
        row()
            .id("pane-grip")
            .debug_selector(|| "divider".into())
            .group("pane-grip")
            .flex_shrink_0()
            .w(px(GUTTER))
            .h_full()
            .justify_center()
            .cursor(CursorStyle::ResizeLeftRight)
            .bg(transparent_black())
            .hover(move |v| v.bg(Rgba { a: 0.14, ..accent }))
            .when(self.nav.resizing, |v| v.bg(Rgba { a: 0.24, ..accent }))
            .child(
                div()
                    .w(px(1.))
                    .h_full()
                    .bg(if self.nav.resizing { accent } else { line })
                    .group_hover("pane-grip", move |v| v.w(px(2.)).bg(accent)),
            )
            .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|app, e: &MouseDownEvent, _, cx| {
                    app.nav.resizing = e.click_count == 1;
                    if !app.nav.resizing {
                        app.nav.ratio = None;
                    }
                    cx.notify();
                }),
            )
    }
    pub fn panes(&self, source: Div, preview: Div, width: f32, cx: &Context<Self>) -> Div {
        let content = div()
            .flex()
            .flex_1()
            .min_h_0()
            .p(px(self.inset()))
            .when(self.panels[0], |v| {
                v.child(self.pane(self.sidebar(cx)).mr(px(GUTTER)))
            });
        let source = self.pane(source);
        let preview = self.pane(if self.assistant.open {
            self.ai_panel(cx)
        } else {
            preview
        });
        let content = match (self.panels[1], self.panels[2] || self.assistant.open) {
            (true, true) if self.nav.reversed => content
                .child(preview)
                .child(self.divider_bar(cx))
                .child(source),
            (true, true) => content
                .child(source)
                .child(self.divider_bar(cx))
                .child(preview),
            (false, true) => content.child(preview),
            (true, false) => content.child(source),
            _ => content,
        };
        content.when(!self.assistant.open, |v| {
            v.child(self.scroll_probe(width, cx))
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::{Command, Format, Panel, Root, Workspace};
    use gpui::{point, px, size, AppContext, MouseButton, TestAppContext};

    #[gpui::test]
    fn pane_layout_and_navigation(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        cx.update(crate::bind_workspace_keys);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::with_markdown(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        cx.simulate_resize(size(px(940.), px(580.)));
        cx.run_until_parked();
        let strip = cx.debug_bounds("document-strip").unwrap();
        for name in ["sidebar-strip", "preview-strip"] {
            let other = cx.debug_bounds(name).unwrap();
            assert_eq!((strip.top(), strip.bottom()), (other.top(), other.bottom()));
        }
        let pane = cx.debug_bounds("source-pane").unwrap();
        let divider = cx.debug_bounds("divider").unwrap();
        assert_eq!(pane.right(), divider.left());
        assert_eq!(
            divider.right(),
            cx.debug_bounds("paper-scroll").unwrap().left()
        );
        assert_eq!(pane.left(), px(crate::sidebar::WIDTH + 2. * super::GUTTER));
        let grip = divider.center();
        let dest = point(grip.x - px(45.), grip.y);
        cx.simulate_mouse_down(grip, MouseButton::Left, Default::default());
        cx.simulate_mouse_move(dest, MouseButton::Left, Default::default());
        cx.simulate_mouse_up(dest, MouseButton::Left, Default::default());
        assert_eq!(cx.debug_bounds("divider").unwrap().center(), dest);
        let width = cx.debug_bounds("source-pane").unwrap().size.width;
        cx.update(|w, cx| view.update(cx, |app, cx| app.handle(Command::SwapPanes, w, cx)));
        cx.run_until_parked();
        let source = cx.debug_bounds("source-pane").unwrap();
        assert_eq!(source.size.width, width);
        assert!(cx.debug_bounds("paper-scroll").unwrap().right() < source.left());
        cx.simulate_keystrokes("f8");
        cx.update(|_, cx| assert_eq!(view.read(cx).panels, [false, true, false]));
        for width in [1728., 940.] {
            cx.simulate_resize(size(px(width), px(720.)));
            cx.run_until_parked();
            let source = cx.debug_bounds("source-pane").unwrap();
            let body = cx.debug_bounds("editor-body").unwrap();
            assert_eq!(source.size.width, px(width));
            assert_eq!(body.left(), source.left());
            assert!(source.right() - body.right() <= px(8.));
        }
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.handle(Command::FocusMode, w, cx);
                assert_eq!(app.panels, [true, true, true]);
                assert!(app.nav.reversed);
                app.handle(Command::NewMenu, w, cx);
            })
        });
        cx.run_until_parked();
        let menu_item = cx.debug_bounds("new-md").unwrap().center();
        cx.simulate_click(menu_item, Default::default());
        cx.update(|w, cx| {
            let app = view.read(cx);
            assert_eq!(app.id, 2);
            app.editor
                .clone()
                .update(cx, |e, cx| e.set_value("one\ntwo\nthree", w, cx));
        });
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-l"
        } else {
            "ctrl-l"
        });
        cx.simulate_input("3");
        cx.simulate_keystrokes("enter");
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                assert!(!app.popup_open());
                assert_eq!(app.editor.read(cx).cursor_position().line, 2);
                app.handle(Command::New(Format::Typst), w, cx);
                app.handle(Command::History(false), w, cx);
                assert_eq!(app.id, 2);
                assert_eq!(app.editor.read(cx).cursor_position().line, 2);
                app.handle(Command::History(false), w, cx);
                assert_eq!(app.editor.read(cx).cursor_position().line, 0);
                app.handle(Command::History(true), w, cx);
                assert_eq!(app.editor.read(cx).cursor_position().line, 2);
                app.handle(Command::History(true), w, cx);
                assert_eq!(app.id, 3);
                app.handle(Command::Prompt(false), w, cx);
            })
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("escape");
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                assert!(!app.popup_open());
                app.handle(Command::Toggle(Panel::Editor), w, cx);
            })
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("f8");
        cx.update(|_, cx| assert_eq!(view.read(cx).panels, [false, true, false]));
        cx.simulate_keystrokes("f8");
        cx.update(|_, cx| assert_eq!(view.read(cx).panels, [true, false, true]));
    }
}

fn engine_title(engine: &str) -> &str {
    match engine {
        "xelatex" => "XeLaTeX",
        "lualatex" => "LuaLaTeX",
        "pdflatex" => "pdfLaTeX",
        other => other,
    }
}
impl Workspace {
    pub fn engine_button(&self, cx: &Context<Self>) -> Stateful<Div> {
        let tint = self.tint();
        let hover = self.hover_fill();
        let tip = format!(
            "{} · {}",
            self.tr("编译引擎"),
            self.latex_engine
                .map(engine_title)
                .unwrap_or(self.tr("自动识别"))
        );
        row()
            .id("engine-choice")
            .debug_selector(|| "engine-choice".into())
            .h(px(30.))
            .w(px(46.))
            .gap(px(2.))
            .justify_center()
            .flex_shrink_0()
            .when(self.nav.engines.is_some(), |v| v.bg(tint))
            .cursor_pointer()
            .hover(move |v| v.bg(hover))
            .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
            .child(header::glyph("tabler/package", 18., self.icon_ink()))
            .child(header::glyph("tabler/chevron-down", 13., self.icon_ink()))
            .on_click(cx.listener(|app, e: &ClickEvent, w, cx| {
                app.handle(Command::Engines(e.position().x), w, cx)
            }))
    }
    pub fn engine_menu(&self, menu: Div, installed: &[&'static str], cx: &Context<Self>) -> Div {
        let tint = self.tint();
        let hover = self.hover_fill();
        let mut menu = menu.p_2().gap_1().text_size(px(13.)).child(
            div()
                .px_2()
                .text_xs()
                .text_color(self.muted_ink())
                .child(self.tr("编译引擎")),
        );
        for engine in std::iter::once(None).chain(installed.iter().copied().map(Some)) {
            let id = engine.unwrap_or("detect");
            menu = menu.child(
                row()
                    .id(id)
                    .debug_selector(move || id.into())
                    .h(px(32.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .px_2()
                    .when_else(
                        engine == self.latex_engine,
                        |v| v.bg(tint),
                        |v| v.hover(move |v| v.bg(hover)),
                    )
                    .child(engine.map(engine_title).unwrap_or(self.tr("自动识别")))
                    .child(spacer())
                    .when(engine == self.latex_engine, |v| {
                        v.child(header::glyph(
                            "tabler/check",
                            15.,
                            self.settings.header_accent(),
                        ))
                    })
                    .on_click(cx.listener(move |app, _, w, cx| {
                        app.handle(Command::SetEngine(engine), w, cx)
                    })),
            );
        }
        menu.child(
            div()
                .px_2()
                .py_1()
                .text_xs()
                .text_color(self.muted_ink())
                .child(self.tr(if installed.is_empty() {
                    "请安装 TeX Live、MacTeX 或 MiKTeX"
                } else {
                    "仅用于当前标签。自动识别优先读取主文件的引擎指令。"
                })),
        )
    }
}
