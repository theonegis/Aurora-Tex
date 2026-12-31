// Adapted from BiliMusic's desktop Palette and title_bar.
// Required Notice: Copyright (c) 2026 Zhenyu Tan. BiliMusic was originally
// created by Zhenyu Tan (https://github.com/theonegis/BiliMusic).
use gpui::{
    div, img, linear_color_stop, linear_gradient, px, rgb, Background, Div, FontWeight, Hsla,
    ImageSource, ObjectFit, ParentElement, Rgba, Styled, StyledImage,
};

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

    pub fn background(&self) -> Background {
        linear_gradient(
            98.,
            linear_color_stop(self.tint, 0.),
            linear_color_stop(self.dock, 1.),
        )
    }

    pub fn brand(&self, logo: ImageSource, name: &'static str, label: bool) -> Div {
        div()
            .flex()
            .items_center()
            .flex_shrink_0()
            .gap(px(8.))
            .text_color(self.ink)
            .text_size(px(14.))
            .font_weight(FontWeight::BOLD)
            .child(
                img(logo)
                    .size(px(24.))
                    .flex_shrink_0()
                    .object_fit(ObjectFit::Contain),
            )
            .children(label.then_some(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
