// Adapted from BiliMusic's desktop Palette and title_bar.
// Required Notice: Copyright (c) 2026 Zhenyu Tan. BiliMusic was originally
// created by Zhenyu Tan (https://github.com/theonegis/BiliMusic).
use gpui::{
    div, linear_color_stop, linear_gradient, px, rgb, size, Background, Div, Hsla, Pixels, Rgba,
    Size, Styled,
};

pub const HEIGHT: f32 = 40.;

pub fn control_size(windows: bool) -> Size<Pixels> {
    let side = px(if windows { HEIGHT } else { 28. });
    size(side, side)
}

pub struct Caption {
    pub tint: Rgba,
    pub dock: Rgba,
    pub edge: Rgba,
    pub ink: Rgba,
}

impl Caption {
    pub fn new(dark: bool, accent: Option<Rgba>) -> Self {
        let colors = if dark {
            [0x214c50, 0x162f36, 0x36565d, 0xe7f6f4]
        } else {
            [0xd4efea, 0xf4faf9, 0xcbdfdf, 0x15383e]
        };
        let [tint, dock, edge, ink] = colors.map(|value| {
            let Some(seed) = accent.map(Hsla::from) else {
                return rgb(value);
            };
            let mut color = Hsla::from(rgb(value));
            color.h = (color.h + seed.h - Hsla::from(rgb(0x087977)).h).rem_euclid(1.);
            color.s *= (seed.s * 1.7 + 0.12).clamp(0.2, 1.);
            color.into()
        });
        Self {
            tint,
            dock,
            edge,
            ink,
        }
    }

    // Paint last so the divider stays visible over full-height Windows hover fills.
    pub fn divider(&self) -> Div {
        div()
            .absolute()
            .bottom_0()
            .left_0()
            .right_0()
            .h(px(1.))
            .bg(self.edge)
    }

    pub fn background(&self) -> Background {
        linear_gradient(
            98.,
            linear_color_stop(self.tint, 0.),
            linear_color_stop(self.dock, 1.),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_control_metrics() {
        let windows = control_size(true);
        let linux = control_size(false);
        assert_eq!(windows, size(px(40.), px(40.)));
        assert_eq!(windows.height, px(HEIGHT));
        assert_eq!(linux.width, linux.height);
        assert_eq!((px(HEIGHT) - linux.height) / 2., px(6.));
    }

    #[test]
    fn matches_bilimusic_caption() {
        let light = Caption::new(false, None);
        let dark = Caption::new(true, None);
        assert_eq!(
            [light.tint, light.dock, light.edge, light.ink],
            [0xd4efea, 0xf4faf9, 0xcbdfdf, 0x15383e].map(rgb)
        );
        assert_eq!(
            [dark.tint, dark.dock, dark.edge, dark.ink],
            [0x214c50, 0x162f36, 0x36565d, 0xe7f6f4].map(rgb)
        );
        let blue = Caption::new(false, Some(rgb(0x4e86d8)));
        assert_ne!(blue.tint, light.tint);
        assert_eq!(blue.tint.a, 1.);
    }
}
