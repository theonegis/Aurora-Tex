// From:
// https://github.com/zed-industries/zed/blob/a8afc63a91f6b75528540dcffe73dc8ce0c92ad8/crates/gpui/examples/window_shadow.rs
use gpui::{
    AnyElement, App, Bounds, CursorStyle, Decorations, Edges, HitboxBehavior, Hsla,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement, Pixels, Point, RenderOnce,
    ResizeEdge, Size, Styled as _, Window, canvas, div, point, prelude::FluentBuilder as _, px,
};

use crate::ActiveTheme;

#[cfg(not(target_os = "linux"))]
const SHADOW_SIZE: Pixels = px(0.0);
#[cfg(target_os = "linux")]
const SHADOW_SIZE: Pixels = px(12.0);
const BORDER_SIZE: Pixels = px(1.0);
pub(crate) const BORDER_RADIUS: Pixels = px(0.0);

/// Create a new window border.
pub fn window_border() -> WindowBorder {
    WindowBorder::new()
}

/// Window border use to render a custom window border and shadow for Linux.
#[derive(IntoElement, Default)]
pub struct WindowBorder {
    children: Vec<AnyElement>,
}

impl WindowBorder {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }
}

/// Get the window paddings.
pub fn window_paddings(window: &Window) -> Edges<Pixels> {
    insets(window.window_decorations(), SHADOW_SIZE)
}

/// Workspace insets including the border stroke, in logical surface pixels.
pub fn window_content_insets(window: &Window) -> Edges<Pixels> {
    insets(window.window_decorations(), SHADOW_SIZE + BORDER_SIZE)
}

fn insets(decorations: Decorations, margin: Pixels) -> Edges<Pixels> {
    let Decorations::Client { tiling } = decorations else {
        return Edges::all(px(0.));
    };
    let edge = |tiled: bool| if tiled { px(0.) } else { margin };
    Edges {
        top: edge(tiling.top),
        bottom: edge(tiling.bottom),
        left: edge(tiling.left),
        right: edge(tiling.right),
    }
}

impl ParentElement for WindowBorder {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for WindowBorder {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let decorations = window.window_decorations();
        window.set_client_inset(SHADOW_SIZE);

        div()
            .id("window-backdrop")
            .bg(gpui::transparent_black())
            .map(|div| match decorations {
                Decorations::Server => div,
                Decorations::Client { tiling, .. } => div
                    .bg(gpui::transparent_black())
                    .child(
                        canvas(
                            |_bounds, window, _| {
                                window.insert_hitbox(
                                    Bounds::new(point(px(0.0), px(0.0)), window.viewport_size()),
                                    HitboxBehavior::Normal,
                                )
                            },
                            move |_bounds, hitbox, window, _| {
                                let mouse = window.mouse_position();
                                let size = window.viewport_size();
                                let Some(edge) = resize_edge(mouse, window_paddings(window), size)
                                else {
                                    return;
                                };
                                window.set_cursor_style(
                                    match edge {
                                        ResizeEdge::Top | ResizeEdge::Bottom => {
                                            CursorStyle::ResizeUpDown
                                        }
                                        ResizeEdge::Left | ResizeEdge::Right => {
                                            CursorStyle::ResizeLeftRight
                                        }
                                        ResizeEdge::TopLeft | ResizeEdge::BottomRight => {
                                            CursorStyle::ResizeUpLeftDownRight
                                        }
                                        ResizeEdge::TopRight | ResizeEdge::BottomLeft => {
                                            CursorStyle::ResizeUpRightDownLeft
                                        }
                                    },
                                    &hitbox,
                                );
                            },
                        )
                        .size_full()
                        .absolute(),
                    )
                    .when(!(tiling.top || tiling.right), |div| {
                        div.rounded_tr(BORDER_RADIUS)
                    })
                    .when(!(tiling.top || tiling.left), |div| {
                        div.rounded_tl(BORDER_RADIUS)
                    })
                    .when(!tiling.top, |div| div.pt(SHADOW_SIZE))
                    .when(!tiling.bottom, |div| div.pb(SHADOW_SIZE))
                    .when(!tiling.left, |div| div.pl(SHADOW_SIZE))
                    .when(!tiling.right, |div| div.pr(SHADOW_SIZE))
                    .on_mouse_down(MouseButton::Left, move |_, window, _| {
                        let size = window.viewport_size();
                        let pos = window.mouse_position();

                        match resize_edge(pos, window_paddings(window), size) {
                            Some(edge) => window.start_window_resize(edge),
                            None => {}
                        };
                    }),
            })
            .size_full()
            .child(
                div()
                    .map(|div| match decorations {
                        Decorations::Server => div,
                        Decorations::Client { tiling } => div
                            .when(!(tiling.top || tiling.right), |div| {
                                div.rounded_tr(BORDER_RADIUS)
                            })
                            .when(!(tiling.top || tiling.left), |div| {
                                div.rounded_tl(BORDER_RADIUS)
                            })
                            .border_color(cx.theme().window_border)
                            .when(!tiling.top, |div| div.border_t(BORDER_SIZE))
                            .when(!tiling.bottom, |div| div.border_b(BORDER_SIZE))
                            .when(!tiling.left, |div| div.border_l(BORDER_SIZE))
                            .when(!tiling.right, |div| div.border_r(BORDER_SIZE))
                            .when(!tiling.is_tiled(), |div| {
                                div.shadow(vec![gpui::BoxShadow {
                                    color: Hsla {
                                        h: 0.,
                                        s: 0.,
                                        l: 0.,
                                        a: 0.3,
                                    },
                                    blur_radius: SHADOW_SIZE / 2.,
                                    spread_radius: px(0.),
                                    offset: point(px(0.0), px(0.0)),
                                }])
                            }),
                    })
                    .on_mouse_move(|_e, _, cx| {
                        cx.stop_propagation();
                    })
                    .bg(gpui::transparent_black())
                    .size_full()
                    .children(self.children),
            )
    }
}

// A tiled edge has no resize gutter. Never turn clicks inside a maximized
// window (including the title bar controls) into a compositor resize request.
fn resize_edge(pos: Point<Pixels>, edges: Edges<Pixels>, size: Size<Pixels>) -> Option<ResizeEdge> {
    if pos.x < px(0.) || pos.y < px(0.) || pos.x >= size.width || pos.y >= size.height {
        return None;
    }
    let horizontal = if pos.x < edges.left {
        -1
    } else if pos.x >= size.width - edges.right {
        1
    } else {
        0
    };
    let vertical = if pos.y < edges.top {
        -1
    } else if pos.y >= size.height - edges.bottom {
        1
    } else {
        0
    };
    use ResizeEdge::*;
    Some(match (horizontal, vertical) {
        (-1, -1) => TopLeft,
        (1, -1) => TopRight,
        (0, -1) => Top,
        (-1, 1) => BottomLeft,
        (1, 1) => BottomRight,
        (0, 1) => Bottom,
        (-1, 0) => Left,
        (1, 0) => Right,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{insets, resize_edge};
    use gpui::{Decorations, ResizeEdge, Tiling, point, px, size};

    #[test]
    fn wayland_gutters_follow_the_compositor() {
        let size = size(px(940.), px(580.));
        let edge = |tiling, x, y| {
            resize_edge(
                point(px(x), px(y)),
                insets(Decorations::Client { tiling }, px(12.)),
                size,
            )
        };
        assert_eq!(edge(Tiling::default(), 1., 1.), Some(ResizeEdge::TopLeft));
        assert_eq!(
            edge(Tiling::default(), 939., 578.),
            Some(ResizeEdge::BottomRight)
        );
        assert_eq!(edge(Tiling::tiled(), 939., 1.), None);
        assert_eq!(edge(Tiling::tiled(), 0., 579.), None);
        let half = Tiling {
            left: true,
            top: true,
            bottom: true,
            right: false,
        };
        assert_eq!(edge(half, 1., 1.), None);
        assert_eq!(edge(half, 939., 1.), Some(ResizeEdge::Right));
        assert_eq!(edge(half, 927.5, 2.), None);
        let content = insets(Decorations::Client { tiling: half }, px(13.));
        assert_eq!(content.left + content.right, px(13.));
        assert_eq!(insets(Decorations::Server, px(13.)).right, px(0.));
    }
}
