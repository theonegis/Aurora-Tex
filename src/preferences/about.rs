use super::*;
use std::sync::LazyLock;

const LICENSE: &str = include_str!("../../LICENSE");
const COMMERCIAL: &str = include_str!("../../COMMERCIAL-LICENSE.md");
const EMAIL: &str = "614106917@qq.com";
const HOME: &str = env!("CARGO_PKG_HOMEPAGE");
const REPO: &str = env!("CARGO_PKG_REPOSITORY");

#[derive(Clone, Copy, PartialEq)]
pub enum AboutDetail {
    WeChat,
    Alipay,
    License,
}

impl AboutDetail {
    fn image(self) -> Arc<Image> {
        static WECHAT: LazyLock<Arc<Image>> = LazyLock::new(|| {
            Arc::new(Image::from_bytes(
                ImageFormat::Jpeg,
                include_bytes!("../../assets/support/wechat.jpg").to_vec(),
            ))
        });
        static ALIPAY: LazyLock<Arc<Image>> = LazyLock::new(|| {
            Arc::new(Image::from_bytes(
                ImageFormat::Jpeg,
                include_bytes!("../../assets/support/alipay.jpg").to_vec(),
            ))
        });
        match self {
            Self::WeChat => WECHAT.clone(),
            Self::Alipay => ALIPAY.clone(),
            Self::License => unreachable!(),
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::WeChat => "微信",
            Self::Alipay => "支付宝",
            Self::License => "PolyForm Noncommercial License 1.0.0",
        }
    }
}

impl Workspace {
    pub(super) fn about_page(&self, cx: &Context<Self>) -> Div {
        let accent = self.style_settings().header_accent();
        let mut info = self
            .block()
            .flex_1()
            .p_4()
            .gap_3()
            .child(
                row()
                    .child(
                        div()
                            .text_size(px(19.))
                            .font_weight(FontWeight::BOLD)
                            .child("AuroraTex"),
                    )
                    .child(spacer())
                    .child(self.tag(format!("v{}", env!("CARGO_PKG_VERSION")))),
            )
            .child(div().h(px(1.)).bg(self.line()));
        for (key, value, url) in [
            ("作者", "TheOneGIS (Zhenyu Tan)", None),
            ("联系方式", EMAIL, Some(format!("mailto:{EMAIL}"))),
            ("个人主页", "theonegis.github.io", Some(HOME.into())),
            ("项目主页", "theonegis/AuroraTex", Some(REPO.into())),
            ("版权声明", "© 2026 Zhenyu Tan", None),
        ] {
            let field = row()
                .gap_1()
                .id(key)
                .child(value)
                .when_some(url, |v, url: String| {
                    v.cursor_pointer()
                        .text_color(accent)
                        .child(glyph("lucide/arrow-square-out", 13., accent))
                        .on_click(move |_, _, cx| cx.open_url(&url))
                });
            info = info.child(
                row()
                    .justify_between()
                    .child(div().text_color(self.muted_ink()).child(self.tr(key)))
                    .child(field),
            );
        }
        let hover = self.hover_fill();
        info = info.child(
            column()
                .p_3()
                .gap_2()
                .rounded_md()
                .bg(self.well())
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(AboutDetail::License.title()),
                )
                .child(
                    div()
                        .text_color(self.muted_ink())
                        .child(self.tr("商业使用请联系作者获取书面授权。")),
                )
                .child(
                    row()
                        .id("view-license")
                        .debug_selector(|| "view-license".into())
                        .gap_1()
                        .cursor_pointer()
                        .text_color(accent)
                        .child(self.tr("查看许可证"))
                        .child(glyph("lucide/caret-right", 14., accent))
                        .on_click(cx.listener(|app, _, _, cx| {
                            app.about_detail = Some(AboutDetail::License);
                            cx.notify();
                        })),
                ),
        );
        let mut codes = row().gap_2();
        for (id, code) in [
            ("wechat", AboutDetail::WeChat),
            ("alipay", AboutDetail::Alipay),
        ] {
            codes = codes.child(
                column()
                    .id(id)
                    .debug_selector(move || id.into())
                    .flex_1()
                    .p_1()
                    .gap_2()
                    .items_center()
                    .rounded(px(10.))
                    .border_1()
                    .border_color(self.line())
                    .bg(self.well())
                    .hover(move |v| v.bg(hover).border_color(accent))
                    .cursor_pointer()
                    .child(img(code.image()).w_full().h(px(196.)).rounded_md())
                    .child(
                        div()
                            .pb_1()
                            .font_weight(FontWeight::MEDIUM)
                            .child(self.tr(code.title())),
                    )
                    .on_click(cx.listener(move |app, _, _, cx| {
                        app.about_detail = Some(code);
                        cx.notify();
                    })),
            );
        }
        let support = self
            .block()
            .flex_1()
            .gap_3()
            .p_4()
            .child(
                row()
                    .child(glyph("lucide/heart", 19., accent))
                    .child(
                        div()
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.tr("支持作者")),
                    ),
            )
            .child(
                div()
                    .text_color(self.muted_ink())
                    .line_height(px(20.))
                    .child(self.tr("欢迎自愿打赏，支持 Aurora 系列工具的开发。点击收款码可放大。")),
            )
            .child(codes);
        div()
            .flex()
            .flex_shrink_0()
            .text_size(px(13.))
            .gap_4()
            .child(info)
            .child(support)
    }

    pub(super) fn about_overlay(&self, detail: AboutDetail, cx: &Context<Self>) -> Div {
        let license = detail == AboutDetail::License;
        let close = cx.listener(|app, _, _, cx| {
            app.about_detail = None;
            cx.notify();
        });
        let hover = self.hover_fill();
        let card = self
            .block()
            .debug_selector(|| "about-overlay".into())
            .bg(self.elevated())
            .rounded(px(12.))
            .occlude()
            .p_4()
            .gap_3()
            .shadow_lg()
            .h(relative(0.94))
            .w(px(if license { 650. } else { 415. }))
            .child(
                row()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.tr(detail.title())),
                    )
                    .child(spacer())
                    .child(
                        row()
                            .id("close-about")
                            .size(px(27.))
                            .justify_center()
                            .rounded_md()
                            .cursor_pointer()
                            .bg(self.well())
                            .hover(move |v| v.bg(hover))
                            .child(glyph("lucide/x", 16., self.icon_ink()))
                            .on_click(close),
                    ),
            )
            .when_else(
                license,
                |v| {
                    let mut body = column()
                        .id("license-scroll")
                        .flex_1()
                        .overflow_y_scroll()
                        .gap_2()
                        .pr_2()
                        .text_size(px(13.))
                        .line_height(px(20.));
                    for line in LICENSE
                        .lines()
                        .chain(COMMERCIAL.lines())
                        .filter(|s| !s.is_empty())
                    {
                        let text = line.trim_start_matches('#').trim().trim_matches('*');
                        body = body.child(
                            div()
                                .flex_shrink_0()
                                .when(line.starts_with('#'), |d| {
                                    d.mt_2().font_weight(FontWeight::SEMIBOLD)
                                })
                                .child(text),
                        );
                    }
                    v.child(body)
                },
                |v| v.child(img(detail.image()).flex_1().min_h_0().w_full().rounded_md()),
            );
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("dismiss-about")
                    .absolute()
                    .inset_0()
                    .bg(rgba(0x00000066))
                    .occlude()
                    .on_click(cx.listener(|app, _, _, cx| {
                        app.about_detail = None;
                        cx.notify();
                    })),
            )
            .child(card)
    }
}
