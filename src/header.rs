use crate::Workspace;
use gpui::{prelude::FluentBuilder, *};
use gpui_component::tooltip::Tooltip;

pub const HEIGHT: f32 = 42.;

// GPUI paints an SVG only when its own style supplies a mask color.
pub fn glyph(path: &'static str, size: f32, color: Rgba) -> Svg {
    svg()
        .path(path)
        .flex_shrink_0()
        .size(px(size))
        .text_color(color)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Chrome {
    Native,
    Windows,
    Linux,
}

impl Chrome {
    pub fn current(window: &Window) -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        } else if cfg!(target_os = "linux")
            && matches!(window.window_decorations(), Decorations::Client { .. })
        {
            Self::Linux
        } else {
            Self::Native
        }
    }
}

impl Workspace {
    // Limit dragging to the blank region, keeping all tool buttons independent.
    pub fn header_space(&self, chrome: Chrome, cx: &Context<Self>) -> Div {
        div()
            .flex_1()
            .h_full()
            .debug_selector(|| "header-space".into())
            .when(chrome == Chrome::Windows, |d| {
                d.window_control_area(WindowControlArea::Drag)
            })
            .when(chrome == Chrome::Linux, |d| {
                d.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|app, event: &MouseDownEvent, w, _| {
                        if event.click_count == 2 {
                            app.header_press = None;
                            w.zoom_window();
                        } else {
                            app.header_press = Some(event.position);
                        }
                    }),
                )
                .on_mouse_move(cx.listener(|app, event: &MouseMoveEvent, w, _| {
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
            })
    }
    pub fn window_buttons(&self, chrome: Chrome, maximized: bool, cx: &Context<Self>) -> Div {
        use WindowControlArea::*;
        let windows = chrome == Chrome::Windows;
        let ink = self.icon_ink();
        let accent = self.style_settings().accent();
        let middle = if maximized {
            ("icons/window-restore.svg", "还原")
        } else {
            ("icons/window-maximize.svg", "最大化")
        };
        let mut controls = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(if windows { 0. } else { 6. }));
        for (area, path, label) in [
            (Min, "icons/window-minimize.svg", "最小化"),
            (Max, middle.0, middle.1),
            (Close, "icons/window-close.svg", "关闭"),
        ] {
            let label = self.tr(label);
            let hover = if area == Close {
                rgb(0xe81123)
            } else {
                Rgba { a: 0.13, ..ink }
            };
            let button = div()
                .id(path)
                .debug_selector(move || path.into())
                .group("caption-button")
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .tooltip(move |w, cx| Tooltip::new(label).build(w, cx))
                .hover(move |d| d.bg(hover))
                .when_else(
                    windows,
                    // Native hit-testing provides Windows Snap and invokes the close guard.
                    |d| d.w(px(46.)).h(px(HEIGHT)).window_control_area(area),
                    |d| {
                        d.size(px(28.))
                            .rounded_full()
                            .bg(Rgba { a: 0.12, ..accent })
                            .on_click(cx.listener(move |app, _, w, cx| match area {
                                Min => w.minimize_window(),
                                Max => w.zoom_window(),
                                Close if app.documents().all(|d| d.confirm(app, cx)) => {
                                    w.remove_window()
                                }
                                _ => {}
                            }))
                    },
                )
                .child(
                    glyph(path, if windows { 15. } else { 17. }, ink).when(area == Close, |icon| {
                        icon.group_hover("caption-button", |s| s.text_color(rgb(0xffffff)))
                    }),
                );
            controls = controls.child(button);
        }
        controls
    }
    pub fn icon_ink(&self) -> Rgba {
        rgb(if self.style_settings().dark() {
            0xe0e7f0
        } else {
            0x34495e
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{glyph, Chrome, HEIGHT};
    use crate::{icons::Assets, Workspace};
    use gpui::{px, rgb, AppContext, AssetSource, Styled, TestAppContext};
    use gpui_component::Root;
    use resvg::{tiny_skia, usvg};

    #[test]
    fn visible_glyphs() {
        for path in [
            "icons/plus.svg",
            "icons/folder-open.svg",
            "icons/replace.svg",
            "icons/star-off.svg",
            "icons/star.svg",
            "icons/panel-left.svg",
            "icons/panel-right.svg",
            "icons/triangle-alert.svg",
            "icons/circle-x.svg",
            "icons/loader.svg",
            "icons/check.svg",
            "icons/close.svg",
            "icons/info.svg",
            "icons/circle-check.svg",
            "icons/loader-circle.svg",
            "icons/settings.svg",
            "icons/chevron-left.svg",
            "icons/chevron-right.svg",
            "icons/chevron-up.svg",
            "icons/chevron-down.svg",
            "icons/window-minimize.svg",
            "icons/window-maximize.svg",
            "icons/window-restore.svg",
            "icons/window-close.svg",
        ]
        .into_iter()
        .chain(crate::icons::ICONS.iter().map(|(name, _)| *name))
        {
            let bytes = Assets.load(path).unwrap().unwrap();
            let tree = usvg::Tree::from_data(&bytes, &usvg::Options::default()).unwrap();
            let mut pixmap = tiny_skia::Pixmap::new(20, 20).unwrap();
            let scale = 20. / tree.size().width();
            resvg::render(
                &tree,
                tiny_skia::Transform::from_scale(scale, scale),
                &mut pixmap.as_mut(),
            );
            assert!(
                pixmap.pixels().iter().any(|p| p.alpha() > 64),
                "empty icon: {path}"
            );
            for color in [rgb(0x34495e), rgb(0xe0e7f0)] {
                assert_eq!(
                    glyph(path, 20., color).style().text.as_ref().unwrap().color,
                    Some(color.into())
                );
            }
        }
    }
    #[gpui::test]
    fn header_layout(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        // GPUI records debug bounds for the lifetime of a test window.
        for chrome in [Chrome::Windows, Chrome::Linux, Chrome::Native] {
            let (_, cx) = cx.add_window_view(|w, cx| {
                let view = cx.new(|cx| {
                    let mut app = Workspace::new(w, cx);
                    app.test_chrome = Some(chrome);
                    app
                });
                Root::new(view, w, cx)
            });
            cx.simulate_resize(gpui::size(px(940.), px(580.)));
            cx.run_until_parked();
            let files = cx.debug_bounds("file-group").unwrap();
            assert!(files.size.width <= px(128.) && files.size.height <= px(34.));
            let header = cx.debug_bounds("header").unwrap();
            assert_eq!(header.size.height, px(HEIGHT));
            let gap = cx.debug_bounds("header-space").unwrap();
            assert!(gap.size.width > px(32.));
            let close = cx.debug_bounds("icons/window-close.svg");
            if chrome == Chrome::Native {
                assert!(close.is_none());
                continue;
            }
            let close = close.unwrap();
            let min = cx.debug_bounds("icons/window-minimize.svg").unwrap();
            let max = cx
                .debug_bounds("icons/window-maximize.svg")
                .or_else(|| cx.debug_bounds("icons/window-restore.svg"))
                .unwrap();
            assert!(min.right() <= max.left() && max.right() <= close.left());
            assert_eq!(
                header.right() - close.right(),
                px(if chrome == Chrome::Windows { 0. } else { 12. })
            );
        }
    }
}
