use super::{review::Review, Action, Page, POLISH};
use crate::{
    view::{column, row, spacer},
    Command::Ai,
    Workspace,
};
use gpui::{prelude::FluentBuilder, *};
use gpui_component::input::Input;
use std::ops::Range;

impl Workspace {
    pub fn ai_panel(&self, cx: &Context<Self>) -> Div {
        let ai = &self.assistant;
        let header = row()
            .h(px(crate::workbench::STRIP))
            .flex_shrink_0()
            .px_3()
            .border_b_1()
            .border_color(self.line())
            .child(self.section_icon("tabler/sparkles"))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.tr("AI 写作")),
            )
            .child(spacer())
            .child(self.icon("tabler/settings", "AI 设置", Ai(Action::Configure), cx))
            .child(self.icon("tabler/x", "收起 AI 写作", Ai(Action::Toggle), cx));
        let body = if let Some(r) = &ai.review {
            self.ai_review(r, cx)
        } else {
            self.ai_composer(cx)
        };
        column()
            .flex_1()
            .h_full()
            .bg(self.surface())
            .overflow_hidden()
            .debug_selector(|| "ai-panel".into())
            .child(header)
            .when_some(ai.notice, |v, msg| {
                v.child(
                    div()
                        .flex_shrink_0()
                        .py_2()
                        .px_3()
                        .bg(self.tint())
                        .text_sm()
                        .child(self.tr(msg)),
                )
            })
            .child(body)
    }

    fn ai_composer(&self, cx: &Context<Self>) -> Div {
        let ai = &self.assistant;
        let config = ai
            .pending
            .as_ref()
            .map(|pending| &pending.profile)
            .unwrap_or_else(|| self.settings.ai.current());
        let can_switch = self.settings.ai.profiles.len() > 1 && ai.pending.is_none();
        let mut content = column().flex_shrink_0().gap_3().p_4().child(
            column()
                .gap_1()
                .flex_shrink_0()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(self.tr("模型服务")),
                )
                .when(can_switch, |v| v.child(self.profile_choices(cx)))
                .when(!can_switch && !config.name.is_empty(), |v| {
                    v.child(div().text_sm().truncate().child(config.name.clone()))
                })
                .child(div().text_sm().child(config.base_url.clone()))
                .when(!config.model.is_empty(), |v| {
                    v.child(
                        div()
                            .text_sm()
                            .text_color(self.muted_ink())
                            .child(config.model.clone()),
                    )
                }),
        );
        if ai.pending.is_some() {
            content = content
                .child(self.tr("正在生成修改建议…"))
                .child(row().child(self.button(
                    "ai-cancel",
                    "取消",
                    Ai(Action::Cancel),
                    false,
                    cx,
                )));
        } else if config.model.is_empty() {
            content = content
                .child(
                    div()
                        .text_sm()
                        .text_color(self.muted_ink())
                        .child(self.tr("连接本机模型或填写云端 API Key，即可对比原文和改稿。")),
                )
                .child(row().child(self.button(
                    "ai-setup",
                    "配置模型",
                    Ai(Action::Configure),
                    true,
                    cx,
                )));
        } else {
            let editor = self.editor.read(cx);
            let range = editor.selected_byte_range();
            let selection = !range.is_empty();
            let text = editor.value();
            let count = if selection {
                &text[range]
            } else {
                text.as_str()
            }
            .chars()
            .count();
            let current = ai.prompt.read(cx).value();
            let prompts = self.preset_group(
                [
                    ("润色", POLISH),
                    ("校对", "仅纠正拼写、语法和标点错误。"),
                    ("精简", "删去冗余表达，保留论据和结论。"),
                ]
                .map(|(label, instruction)| {
                    (
                        label,
                        Ai(Action::Prompt(instruction)),
                        current.as_str() == self.tr(instruction),
                    )
                }),
                cx,
            );
            content =
                content
                    .child(
                        div()
                            .mt_2()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.tr("修改要求")),
                    )
                    .child(prompts)
                    .child(Input::new(&ai.prompt).h(px(108.)))
                    .child(
                        row()
                            .flex_wrap()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(self.muted_ink())
                                    .child(format!("{count} {}", self.tr("字符"))),
                            )
                            .child(spacer())
                            .child(
                                self.button(
                                    "ai-send",
                                    if selection {
                                        "发送选区"
                                    } else {
                                        "发送全文"
                                    },
                                    Ai(Action::Request(selection)),
                                    true,
                                    cx,
                                )
                                .debug_selector(|| "ai-send".into()),
                            ),
                    )
                    .child(div().text_sm().text_color(self.muted_ink()).child(self.tr(
                        if selection {
                            "仅发送选中文字和修改要求。接受前不会更改文稿。"
                        } else {
                            "将发送当前文稿全文和修改要求。可先在编辑器中选择一段文字。"
                        },
                    )));
        }
        column().flex_1().child(
            column()
                .id("ai-compose")
                .overflow_y_scroll()
                .flex_1()
                .child(content),
        )
    }

    fn ai_review(&self, r: &Review, cx: &Context<Self>) -> Div {
        let page = self.assistant.page;
        let count = r.remaining();
        let tabs =
            self.joined(
                30.,
                [
                    ("差异", Page::Changes),
                    ("原文", Page::Original),
                    ("AI 改稿", Page::Proposed),
                ]
                .into_iter()
                .enumerate()
                .map(|(i, (label, target))| {
                    let hover = self.hover_fill();
                    row()
                        .id(("ai-page", i))
                        .px_3()
                        .cursor_pointer()
                        .text_sm()
                        .debug_selector(move || format!("ai-page-{i}").into())
                        .when_else(
                            page == target,
                            |v| v.bg(self.tint()).font_weight(FontWeight::SEMIBOLD),
                            |v| v.hover(move |v| v.bg(hover)),
                        )
                        .child(self.tr(label))
                        .on_click(cx.listener(move |app, _, w, cx| {
                            app.handle(Ai(Action::Show(target)), w, cx)
                        }))
                }),
            );
        let mut body = column().flex_1().gap_2().py_3().px_3().child(
            row()
                .flex_shrink_0()
                .flex_wrap()
                .child(tabs)
                .child(spacer())
                .child(
                    div()
                        .text_sm()
                        .text_color(self.muted_ink())
                        .child(format!("{} {count}", self.tr("待审"))),
                ),
        );
        let h = r.current();
        let mut scroller = column()
            .flex_1()
            .gap_2()
            .id(("ai-diff", r.index * 3 + page as usize))
            .overflow_y_scroll();
        if page == Page::Changes {
            body = body.child(
                row()
                    .flex_shrink_0()
                    .text_sm()
                    .child(div().child(format!(
                        "{} {}   ·   {} / {}",
                        self.tr("原文行"),
                        h.line,
                        r.index + 1,
                        r.hunks.len()
                    )))
                    .child(spacer())
                    .when(count > 1, |v| {
                        v.child(self.joined(
                            28.,
                            [
                                self.icon(
                                    "tabler/chevron-left",
                                    "上一处",
                                    Ai(Action::Step(-1)),
                                    cx,
                                ),
                                self.icon(
                                    "tabler/chevron-right",
                                    "下一处",
                                    Ai(Action::Step(1)),
                                    cx,
                                ),
                            ],
                        ))
                    }),
            );
            scroller = scroller
                .child(self.ai_excerpt(false, &r.original[h.before.clone()], &h.removed))
                .child(self.ai_excerpt(true, &r.proposed[h.after.clone()], &h.added));
        } else {
            let added = page == Page::Proposed;
            let full = if added { &r.proposed } else { &r.original };
            let (_, highlight) = self.diff_style(added);
            scroller = scroller.child(
                div()
                    .flex_shrink_0()
                    .whitespace_normal()
                    .text_size(px(self.settings.editor_size as f32))
                    .child(
                        StyledText::new(full.clone())
                            .with_highlights(r.highlights(added).map(|range| (range, highlight))),
                    ),
            );
        }
        let footer = row()
            .flex_shrink_0()
            .flex_wrap()
            .pt_2()
            .border_t_1()
            .border_color(self.line())
            .when(count > 1 || page != Page::Changes, |v| {
                v.child(
                    self.button(
                        "ai-reject-all",
                        "全部拒绝",
                        Ai(Action::RejectAll),
                        false,
                        cx,
                    )
                    .text_sm(),
                )
                .child(
                    self.button(
                        "ai-accept-all",
                        "全部接受",
                        Ai(Action::AcceptAll),
                        false,
                        cx,
                    )
                    .text_sm(),
                )
            })
            .when(page == Page::Changes, |v| {
                v.child(spacer())
                    .child(
                        self.button("ai-reject", "拒绝", Ai(Action::Reject), false, cx)
                            .debug_selector(|| "ai-reject".into())
                            .text_sm(),
                    )
                    .child(
                        self.button("ai-accept", "接受", Ai(Action::Accept), true, cx)
                            .debug_selector(|| "ai-accept".into())
                            .text_sm(),
                    )
            });
        body.child(scroller).child(footer)
    }

    fn diff_style(&self, added: bool) -> (Rgba, HighlightStyle) {
        let color = rgb(match (self.settings.dark(), added) {
            (true, true) => 0x6de8a7,
            (true, false) => 0xff9b9b,
            (false, true) => 0x137448,
            (false, false) => 0xb83042,
        });
        let highlight = HighlightStyle {
            color: Some(color.into()),
            font_weight: Some(FontWeight::SEMIBOLD),
            background_color: Some(Rgba { a: 0.15, ..color }.into()),
            ..Default::default()
        };
        (color, highlight)
    }

    fn ai_excerpt(&self, added: bool, text: &str, spans: &[Range<usize>]) -> Div {
        let (color, highlight) = self.diff_style(added);
        let label = if added { "＋ AI 改稿" } else { "− 原文" };
        let source = if text.is_empty() {
            div()
                .text_sm()
                .text_color(self.muted_ink())
                .child(self.tr(if added {
                    "删除此处"
                } else {
                    "在此插入"
                }))
        } else {
            div()
                .whitespace_normal()
                .text_size(px(self.settings.editor_size as f32))
                .child(
                    StyledText::new(text.to_owned())
                        .with_highlights(spans.iter().cloned().map(|range| (range, highlight))),
                )
        };
        column()
            .flex_shrink_0()
            .rounded(px(9.))
            .p_3()
            .gap_2()
            .bg(Rgba { a: 0.08, ..color })
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color)
                    .child(self.tr(label)),
            )
            .child(source)
    }
}
