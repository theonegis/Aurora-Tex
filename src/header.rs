use crate::{settings::Settings, Workspace};
use gpui::{prelude::FluentBuilder, *};
use gpui_component::tooltip::Tooltip;

pub use crate::caption::HEIGHT;

impl Settings {
    pub fn caption(&self) -> crate::caption::Caption {
        let mut palette = crate::caption::Caption::new(
            self.dark(),
            (self.theme != 4).then(|| rgb(crate::settings::THEMES[self.theme].1)),
        );
        if !self.mica {
            palette.tint = palette.dock;
        }
        palette
    }

    pub fn header_accent(&self) -> Rgba {
        if self.dark() {
            self.accent()
        } else {
            self.accent().blend(rgba(0x081b2b60))
        }
    }
}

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
    Mac,
    Windows,
    Linux,
}

impl Chrome {
    pub fn left_inset(self, window: &Window) -> f32 {
        if self == Self::Mac && !window.is_fullscreen() {
            88.
        } else {
            12.
        }
    }

    pub fn current(window: &Window) -> Self {
        if cfg!(target_os = "macos") {
            Self::Mac
        } else if cfg!(target_os = "windows") {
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
    pub fn header(&self, tools: Div, w: &Window) -> Div {
        let palette = self.style_settings().caption();
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .h(px(HEIGHT))
            .rounded_t(gpui_component::window_content_radius(w))
            .bg(palette.background())
            .text_color(palette.ink)
            .relative()
            .child(tools)
            .child(palette.divider().debug_selector(|| "header-divider".into()))
    }

    // Limit dragging to the blank region, keeping all tool buttons independent.
    pub fn header_space(&self, chrome: Chrome, window: &Window, cx: &Context<Self>) -> Div {
        div()
            .flex_1()
            .h_full()
            .debug_selector(|| "header-space".into())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|app, _, w, cx| {
                    if app.popup_open() {
                        app.dismiss(w, cx);
                        cx.notify();
                    }
                }),
            )
            .when(chrome == Chrome::Mac, |d| {
                d.on_mouse_down(MouseButton::Left, |event, w, _| {
                    if event.click_count == 2 {
                        w.titlebar_double_click();
                    } else if event.click_count == 1 {
                        #[cfg(target_os = "macos")]
                        crate::macos::drag_window();
                    }
                })
            })
            .when(chrome == Chrome::Windows, |d| {
                d.window_control_area(WindowControlArea::Drag)
            })
            .when(
                chrome == Chrome::Linux && window.window_controls().window_menu,
                |v| {
                    v.on_mouse_down(MouseButton::Right, |event, w, _| {
                        w.show_window_menu(event.position)
                    })
                },
            )
            .when(chrome == Chrome::Linux, |d| {
                d.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|app, event: &MouseDownEvent, w, _| {
                        if event.click_count == 2 {
                            app.header_press = None;
                            if w.window_controls().maximize {
                                w.zoom_window();
                            }
                        } else {
                            app.header_press = Some(event.position);
                        }
                    }),
                )
            })
    }
    // Adapted from AuroraPDF::render_window_controls.
    // Required Notice: Copyright (c) 2026 Zhenyu Tan. AuroraPDF was originally
    // created by Zhenyu Tan (https://theonegis.github.io).
    pub fn window_buttons(&self, chrome: Chrome, window: &Window, cx: &Context<Self>) -> Div {
        use WindowControlArea::*;
        let windows_style = chrome == Chrome::Windows;
        let supported = window.window_controls();
        let p = self.style_settings();
        let ink = self.icon_ink();
        let button = crate::caption::control_size(windows_style);
        let radius = if windows_style { px(0.0) } else { px(999.0) };
        let icon_size = if windows_style { px(12.0) } else { px(14.0) };
        let gap = if windows_style { px(0.0) } else { px(6.0) };

        let idle_bg = if windows_style {
            transparent_black().into()
        } else {
            Rgba {
                a: if p.dark() { 0.16 } else { 0.14 },
                ..p.accent()
            }
        };
        let hover_bg = Rgba {
            a: if windows_style { 0.08 } else { 0.14 },
            ..ink
        };
        let (maximize_icon, maximize_label) = if window.is_maximized() {
            ("restore", "还原")
        } else {
            ("maximize", "最大化")
        };
        let btn = |name: &'static str, tooltip: &'static str, area: WindowControlArea| {
            let icon_path = match (windows_style, name) {
                (true, "minimize") => "icons/window-minimize.svg",
                (true, "maximize") => "icons/window-maximize.svg",
                (true, "restore") => "icons/window-restore.svg",
                (true, _) => "icons/window-close.svg",
                (false, "minimize") => "window-controls/window-minimize",
                (false, "maximize") => "window-controls/window-maximize",
                (false, "restore") => "window-controls/window-restore",
                (false, _) => "window-controls/window-close",
            };
            let tip = self.tr(tooltip);
            let hover_color = if area == Close {
                rgb(0xe81123)
            } else {
                hover_bg
            };
            let mut el = div()
                .id(icon_path)
                .debug_selector(move || format!("win-{name}"))
                .w(button.width)
                .h(button.height)
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(radius)
                .bg(idle_bg)
                .cursor_pointer()
                .group("window-control")
                .tooltip(move |window, cx| Tooltip::new(tip).build(window, cx))
                .hover(move |s| s.bg(hover_color));
            if windows_style {
                // Windows owns hit testing, Snap Layouts and close requests.
                el = el.window_control_area(area);
            } else {
                el = el
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |app, _, w, cx| match area {
                        Min => w.minimize_window(),
                        Max => w.zoom_window(),
                        Close if app.confirm_exit(cx) => w.remove_window(),
                        _ => {}
                    }));
            }
            el.child(
                glyph(icon_path, icon_size.into(), ink).when(area == Close, |icon| {
                    icon.group_hover("window-control", |v| v.text_color(rgb(0xffffff)))
                }),
            )
        };
        div()
            .flex()
            .h(px(HEIGHT))
            .items_center()
            .flex_shrink_0()
            .gap(gap)
            .when(!windows_style, |v| {
                v.pl(px(6.))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            })
            .when(windows_style || supported.minimize, |v| {
                v.child(btn("minimize", "最小化", Min))
            })
            .when(windows_style || supported.maximize, |v| {
                v.child(btn(maximize_icon, maximize_label, Max))
            })
            .child(btn("close", "关闭", Close))
    }
    pub fn icon_ink(&self) -> Rgba {
        rgb(if self.style_settings().dark() {
            0xe5e5ea
        } else {
            0x2c2c2e
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{glyph, Chrome};
    use crate::{icons::Assets, Workspace};
    use gpui::{px, rgb, AppContext, AssetSource, Styled, TestAppContext};
    use gpui_component::Root;
    use resvg::{tiny_skia, usvg};

    #[test]
    fn material_contrast() {
        use crate::settings::{Appearance, Settings, THEMES};
        fn luminance(color: gpui::Rgba) -> f32 {
            let linear = |v: f32| {
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
        }
        let ratio = |a, b| {
            let (a, b) = (luminance(a), luminance(b));
            (a.max(b) + 0.05) / (a.min(b) + 0.05)
        };
        for theme in 0..THEMES.len() {
            for appearance in [Appearance::Light, Appearance::Dark] {
                let mut s = Settings {
                    theme,
                    appearance,
                    ..Default::default()
                };
                let icon = rgb(if s.dark() { 0xe0e7f0 } else { 0x34495e });
                let fill = s.header_accent();
                assert!(
                    ratio(fill, rgb(if s.dark() { 0x182534 } else { 0xffffff })) >= 4.5,
                    "{theme} {appearance:?} primary"
                );
                let palette = s.caption();
                for stop in [palette.tint, palette.dock] {
                    assert!(ratio(icon, stop) >= 4.5, "{theme} {appearance:?} icon");
                    assert!(
                        ratio(palette.ink, stop) >= 4.5,
                        "{theme} {appearance:?} title"
                    );
                    let hover = stop.blend(gpui::Rgba {
                        a: 0.20,
                        ..s.accent()
                    });
                    assert!(
                        ratio(fill, hover) >= 3.0,
                        "{theme} {appearance:?} hover {}",
                        ratio(fill, hover)
                    );
                }
                s.mica = false;
                assert_eq!(s.caption().tint, s.caption().dock);
            }
        }
    }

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
            let width = if path.starts_with("math/") {
                tree.size().width() as u32
            } else {
                20
            };
            let scale = width as f32 / tree.size().width();
            let mut pixmap =
                tiny_skia::Pixmap::new(width, (tree.size().height() * scale).ceil() as u32)
                    .unwrap();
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
        for chrome in [Chrome::Windows, Chrome::Linux, Chrome::Mac, Chrome::Native] {
            let (_, cx) = cx.add_window_view(|w, cx| {
                let view = cx.new(|cx| {
                    let mut app = Workspace::new(w, cx);
                    app.test_chrome = Some(chrome);
                    app.settings.english = true;
                    app.settings.ui_size = 18;
                    app.settings.ai.enabled = true;
                    app.settings.latex_auto = false;
                    app.load(None, crate::Format::Latex, String::new(), w, cx);
                    app
                });
                Root::new(view, w, cx)
            });
            cx.simulate_resize(gpui::size(px(940.), px(580.)));
            cx.run_until_parked();
            let files = cx.debug_bounds("file-group").unwrap();
            assert!(files.size.width <= px(128.) && files.size.height <= px(34.));
            let header = cx.debug_bounds("header").unwrap();
            assert_eq!(header.size.height, px(40.));
            assert_eq!(header.top(), px(0.));
            let divider = cx.debug_bounds("header-divider").unwrap();
            assert_eq!(divider.size.height, px(1.));
            assert_eq!(divider.bottom(), header.bottom());
            assert_eq!(divider.right(), header.right());
            assert_eq!(
                files.left(),
                px(if chrome == Chrome::Mac { 88. } else { 12. })
            );
            let edit = cx.debug_bounds("editing-group").unwrap();
            let center = header.center().x + px(if chrome == Chrome::Mac { 38. } else { 0. });
            assert!(
                (edit.center().x - center).abs() <= px(1.),
                "{chrome:?} {edit:?}"
            );
            let left_gap = cx.debug_bounds("header-space-left").unwrap();
            assert!(left_gap.size.width > px(32.), "{chrome:?} {left_gap:?}");
            let gap = cx.debug_bounds("header-space").unwrap();
            assert!(gap.size.width > px(32.), "{chrome:?} {gap:?}");
            let close = cx.debug_bounds("win-close");
            if matches!(chrome, Chrome::Mac | Chrome::Native) {
                assert!(close.is_none());
                continue;
            }
            let close = close.unwrap();
            let min = cx.debug_bounds("win-minimize").unwrap();
            let max = cx
                .debug_bounds("win-maximize")
                .or_else(|| cx.debug_bounds("win-restore"))
                .unwrap();
            for control in [min, max, close] {
                assert_eq!(control.center().y, header.center().y, "{chrome:?}");
                let inset = px(if chrome == Chrome::Linux { 6. } else { 0. });
                assert_eq!(control.top() - header.top(), inset);
                assert_eq!(header.bottom() - control.bottom(), inset);
                assert_eq!(control.size.width, control.size.height);
            }
            if chrome == Chrome::Linux {
                assert_eq!(close.size, gpui::size(px(28.), px(28.)));
                assert_eq!(max.left() - min.right(), px(6.));
                assert_eq!(close.left() - max.right(), px(6.));
                assert!(edit.right() < min.left());
            }
            if chrome == Chrome::Windows {
                assert_eq!(min.right(), max.left());
                assert_eq!(max.right(), close.left());
            }
            assert_eq!(
                header.right() - close.right(),
                px(if chrome == Chrome::Windows { 0. } else { 12. })
            );
        }
    }
}
