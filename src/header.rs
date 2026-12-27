use crate::{settings::Settings, Workspace};
use gpui::{prelude::FluentBuilder, *};
use gpui_component::{tooltip::Tooltip, InteractiveElementExt};

pub const HEIGHT: f32 = 42.;
const MAC_TITLE: f32 = 32.;

impl Settings {
    // Aurora gradient stops; opaque here so contrast checks stay exact.
    fn header_stops(&self, active: bool) -> [Rgba; 2] {
        if !self.mica {
            return [rgb(if self.dark() { 0x232326 } else { 0xfafafc }); 2];
        }
        let accent = self.accent();
        let mut neighbor = Hsla::from(accent);
        neighbor.h = (neighbor.h + 0.10).fract();
        let strength = if active { 1. } else { 0.32 };
        let (base, left, right) = if self.dark() {
            (rgb(0x1f2026), 0.20, 0.11)
        } else {
            (rgb(0xf6f7fb), 0.16, 0.08)
        };
        [
            base.blend(Rgba {
                a: left * strength,
                ..accent
            }),
            base.blend(Rgba {
                a: right * strength,
                ..neighbor.into()
            }),
        ]
    }
    pub fn header_background(&self, active: bool) -> Background {
        let [mut left, mut right] = self.header_stops(active);
        if cfg!(target_os = "macos") && self.mica {
            let alpha = if self.dark() { 0.80 } else { 0.78 };
            left.a = alpha;
            right.a = alpha;
        }
        linear_gradient(
            108.,
            linear_color_stop(left, 0.),
            linear_color_stop(right, 1.),
        )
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
    pub fn title_height(self, window: &Window) -> f32 {
        if self == Self::Mac && !window.is_fullscreen() {
            MAC_TITLE
        } else {
            0.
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
    pub fn header(&self, chrome: Chrome, tools: Div, w: &Window) -> Div {
        let s = self.style_settings();
        let title = chrome.title_height(w);
        let sheen = if s.dark() { 0xffffff12 } else { 0xffffff78 };
        let stroke = if s.dark() { 0xffffff1c } else { 0x00000016 };
        let catchlight = if s.dark() { 0xffffff1a } else { 0xffffffb8 };
        // One continuous background under both rows. AppKit owns the traffic lights.
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .relative()
            .h(px(HEIGHT + title))
            .bg(s.header_background(w.is_window_active()))
            .when(s.mica, |v| {
                v.child(div().absolute().inset_0().bg(linear_gradient(
                    180.,
                    linear_color_stop(rgba(sheen), 0.),
                    linear_color_stop(rgba(0xffffff00), 1.),
                )))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(px(1.))
                        .bg(rgba(catchlight)),
                )
            })
            .when(title > 0., |v| {
                v.child(
                    div()
                        .id("mac-title")
                        .debug_selector(|| "mac-title".into())
                        .flex()
                        .h(px(title))
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(self.icon_ink())
                        .opacity(if w.is_window_active() { 0.9 } else { 0.5 })
                        .window_control_area(WindowControlArea::Drag)
                        .on_double_click(|_, w, _| w.titlebar_double_click())
                        .child("AuroraTex"),
                )
            })
            .child(tools.border_b_1().border_color(rgba(stroke)))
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
    pub fn window_buttons(&self, chrome: Chrome, window: &Window, cx: &Context<Self>) -> Div {
        use WindowControlArea::*;
        let windows = chrome == Chrome::Windows;
        let maximized = window.is_maximized();
        let supported = window.window_controls();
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
            if !windows
                && ((area == Min && !supported.minimize) || (area == Max && !supported.maximize))
            {
                continue;
            }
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
                                Close if app.confirm_exit(cx) => w.remove_window(),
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
            0xe5e5ea
        } else {
            0x2c2c2e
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
                assert_ne!(s.header_stops(true), s.header_stops(false));
                for active in [true, false] {
                    for stop in s.header_stops(active) {
                        assert!(ratio(icon, stop) >= 4.5, "{theme} {appearance:?} icon");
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
                }
                s.mica = false;
                assert_eq!(s.header_stops(true), s.header_stops(false));
                assert_eq!(s.header_stops(true)[0], s.header_stops(true)[1]);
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
                    app.active.format = crate::Format::Latex;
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
            let edit = cx.debug_bounds("editing-group").unwrap();
            assert!(
                (edit.center().x - header.center().x).abs() <= px(1.),
                "{chrome:?} {edit:?}"
            );
            let left_gap = cx.debug_bounds("header-space-left").unwrap();
            assert!(left_gap.size.width > px(32.), "{chrome:?} {left_gap:?}");
            let gap = cx.debug_bounds("header-space").unwrap();
            assert!(gap.size.width > px(32.), "{chrome:?} {gap:?}");
            let close = cx.debug_bounds("icons/window-close.svg");
            if chrome == Chrome::Mac {
                let title = cx.debug_bounds("mac-title").unwrap();
                assert_eq!(title.size.height, px(super::MAC_TITLE));
                assert_eq!(title.bottom(), header.top());
            } else {
                assert_eq!(header.top(), px(0.));
            }
            if matches!(chrome, Chrome::Mac | Chrome::Native) {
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
