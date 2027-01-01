use super::{review::Review, Action, Page, POLISH};
use crate::{
    view::{column, row, spacer},
    Command::Ai,
    Workspace,
};
use gpui::{prelude::FluentBuilder, *};
use gpui_component::input::Input;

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
                            "仅发送选中文字和修改要求。应用前不会更改文稿。"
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

    fn ai_review(&self, r: &Review, cx: &Context<Self>) -> Div {
        use Action::*;
        let page = self.assistant.page;
        let count = r.remaining();
        let accepted = r.accepted();
        let comparing = matches!(page, Page::Changes | Page::Columns);
        let tabs = row().flex_shrink_0().flex_wrap().gap_1().children(
            [
                ("行内", Page::Changes),
                ("双栏", Page::Columns),
                ("原文", Page::Original),
                ("AI 改稿", Page::Proposed),
                ("最终稿", Page::Final),
            ]
            .into_iter()
            .map(|(label, target)| {
                let i = target as usize;
                let hover = self.hover_fill();
                row()
                    .id(("ai-page", i))
                    .debug_selector(move || format!("ai-page-{i}"))
                    .rounded_md()
                    .px_2()
                    .py_1()
                    .cursor_pointer()
                    .text_sm()
                    .when_else(
                        page == target,
                        |v| {
                            v.bg(self.tint())
                                .text_color(self.settings.header_accent())
                                .font_weight(FontWeight::SEMIBOLD)
                        },
                        |v| v.hover(move |v| v.bg(hover)),
                    )
                    .child(self.tr(label))
                    .on_click(cx.listener(move |app, _, w, cx| app.handle(Ai(Show(target)), w, cx)))
            }),
        );
        let mut body = column().flex_1().gap_2().p_3().child(tabs);
        let pending_tex = r.latex_count();
        let status = format!(
            "{} {count}   ·   {} {accepted}",
            self.tr("待审"),
            self.tr("已接受")
        );
        let nav = row()
            .flex_shrink_0()
            .flex_wrap()
            .text_sm()
            .child(div().text_color(self.muted_ink()).child(status))
            .when(pending_tex > 0, |v| {
                v.child(
                    self.button("ai-next-tex", "LaTeX", Ai(NextLatex), false, cx)
                        .debug_selector(|| "ai-next-tex".into())
                        .text_xs()
                        .child(pending_tex.to_string()),
                )
            })
            .child(spacer())
            .when(comparing && count > 1, |v| {
                v.child(self.joined(
                    28.,
                    [
                        self.icon("tabler/chevron-left", "上一处", Ai(Step(-1)), cx),
                        self.icon("tabler/chevron-right", "下一处", Ai(Step(1)), cx),
                    ],
                ))
            });
        body = body.child(nav);
        let mut scroller = column()
            .flex_1()
            .gap_2()
            .id(("ai-diff", r.index * 5 + page as usize))
            .overflow_y_scroll();
        if comparing {
            let change = r.current();
            let first = r.edits[change.first].block;
            let partner = change.partner.map(|i| r.edits[i].block);
            if change.partner.is_some() {
                scroller = scroller.child(
                    div()
                        .text_sm()
                        .text_color(self.settings.header_accent())
                        .child(self.tr("关联修改 · 两处一同决定")),
                );
            }
            for block in std::iter::once(first).chain(partner.filter(|b| *b != first)) {
                let label = format!(
                    "{} {}   ·   {} / {}",
                    self.tr("原文行"),
                    r.blocks[block].line,
                    r.index + 1,
                    r.changes.len()
                );
                scroller =
                    scroller.child(div().text_sm().text_color(self.muted_ink()).child(label));
                scroller = if page == Page::Columns {
                    scroller.child(
                        row()
                            .items_start()
                            .flex_shrink_0()
                            .child(self.review_text(r, block, Some(false), cx))
                            .child(self.review_text(r, block, Some(true), cx)),
                    )
                } else {
                    scroller.child(self.review_text(r, block, None, cx))
                };
            }
            if count > 0 {
                scroller =
                    scroller.child(div().text_sm().text_color(self.muted_ink()).child(
                        self.tr("点击红字保留原文，点击绿字采用改稿。下划线标出当前修改。"),
                    ));
            }
        } else {
            let content = if page == Page::Final {
                scroller = scroller.child(div().text_sm().text_color(self.muted_ink()).child(
                    self.tr(if count > 0 {
                        "待审部分暂时保留原文。"
                    } else {
                        "请核对最终稿，应用前不会更改文稿。"
                    }),
                ));
                StyledText::new(r.preview())
            } else {
                let added = page == Page::Proposed;
                let full = if added { &r.proposed } else { &r.original };
                let (_, highlight) = self.diff_style(added);
                StyledText::new(full.clone()).with_highlights(r.edits.iter().filter_map(|e| {
                    let span = if added { &e.after } else { &e.before };
                    (!span.is_empty()).then(|| (span.clone(), highlight))
                }))
            };
            scroller = scroller.child(
                div()
                    .flex_shrink_0()
                    .whitespace_normal()
                    .text_size(px(self.settings.editor_size as f32))
                    .child(content),
            );
        }
        let mut footer = column()
            .gap_2()
            .flex_shrink_0()
            .pt_2()
            .border_t_1()
            .border_color(self.line());
        if count > 0 && comparing {
            footer = footer.child(
                row()
                    .flex_wrap()
                    .flex_shrink_0()
                    .when(count > 1, |v| {
                        v.child(
                            self.button("ai-reject-all", "全部拒绝", Ai(RejectAll), false, cx)
                                .text_sm(),
                        )
                        .child(
                            self.button("ai-accept-all", "全部接受", Ai(AcceptAll), false, cx)
                                .text_sm(),
                        )
                    })
                    .child(spacer())
                    .child(
                        self.button("ai-reject", "拒绝", Ai(Reject), false, cx)
                            .debug_selector(|| "ai-reject".into())
                            .text_sm(),
                    )
                    .child(
                        self.button("ai-accept", "接受", Ai(Accept), true, cx)
                            .debug_selector(|| "ai-accept".into())
                            .text_sm(),
                    ),
            );
        }
        footer = footer.child(
            row()
                .flex_wrap()
                .flex_shrink_0()
                .child(
                    self.button("ai-discard", "放弃本轮", Ai(DiscardReview), false, cx)
                        .text_sm(),
                )
                .when(count < r.changes.len(), |v| {
                    v.child(
                        self.button("ai-undo", "撤回决定", Ai(UndoDecision), false, cx)
                            .debug_selector(|| "ai-undo".into())
                            .text_sm(),
                    )
                })
                .child(spacer())
                .when(!comparing && count > 0, |v| {
                    v.child(
                        self.button("ai-resume", "继续审阅", Ai(Show(Page::Changes)), true, cx)
                            .text_sm(),
                    )
                })
                .when(count == 0 && page != Page::Final, |v| {
                    v.child(
                        self.button("ai-preview", "预览最终稿", Ai(Show(Page::Final)), true, cx)
                            .text_sm(),
                    )
                })
                .when(count == 0 && page == Page::Final, |v| {
                    v.child(
                        self.button(
                            "ai-apply",
                            if accepted > 0 {
                                "应用到文稿"
                            } else {
                                "结束审阅"
                            },
                            Ai(ApplyReview),
                            true,
                            cx,
                        )
                        .debug_selector(|| "ai-apply".into())
                        .text_sm(),
                    )
                }),
        );
        body.child(scroller).child(footer)
    }

    // Build highlights and click targets together, using UTF-8 offsets in the
    // displayed text. Inline mode collapses decided edits to the chosen wording.
    fn review_text(&self, r: &Review, index: usize, side: Option<bool>, cx: &Context<Self>) -> Div {
        let block = &r.blocks[index];
        let mut text = String::new();
        let mut styles = vec![];
        let mut ranges = vec![];
        let mut actions = vec![];
        let mut start = block.before.start;
        for e in &r.edits[block.edits.clone()] {
            text.push_str(&r.original[start..e.before.start]);
            start = e.before.end;
            let decision = r.changes[e.group].accepted;
            for added in [false, true] {
                if side.or(decision).is_some_and(|show| show != added) {
                    continue;
                }
                let part = if added {
                    &r.proposed[e.after.clone()]
                } else {
                    &r.original[e.before.clone()]
                };
                if part.is_empty() {
                    continue;
                }
                let offset = text.len();
                text.push_str(part);
                if decision.is_some() {
                    continue;
                }
                let range = offset..text.len();
                let (_, mut style) = self.diff_style(added);
                if !added && side.is_none() {
                    style.strikethrough = Some(StrikethroughStyle {
                        thickness: px(1.),
                        color: None,
                    });
                }
                if e.group == r.index {
                    style.underline = Some(UnderlineStyle {
                        thickness: px(2.),
                        ..Default::default()
                    });
                }
                styles.push((range.clone(), style));
                ranges.push(range);
                actions.push(Action::Choose(e.group, added));
            }
        }
        text.push_str(&r.original[start..block.before.end]);
        if let Some(added) = side {
            let expected = if added {
                &r.proposed[block.after.clone()]
            } else {
                &r.original[block.before.clone()]
            };
            debug_assert_eq!(text, expected);
        }
        let mut card = column()
            .flex_shrink_0()
            .rounded(px(9.))
            .p_3()
            .gap_2()
            .bg(self.surface())
            .border_1()
            .border_color(self.line())
            .whitespace_normal()
            .text_size(px(self.settings.editor_size as f32));
        if let Some(added) = side {
            card = card.flex_1().child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(self.diff_style(added).0)
                    .child(self.tr(if added { "＋ AI 改稿" } else { "− 原文" })),
            );
        }
        if text.is_empty() {
            return card.child(div().text_sm().text_color(self.muted_ink()).child(self.tr(
                if side == Some(true) {
                    "删除此处"
                } else {
                    "在此插入"
                },
            )));
        }
        let id = index * 3
            + match side {
                None => 0,
                Some(false) => 1,
                Some(true) => 2,
            };
        card.child(
            div().debug_selector(move || format!("ai-text-{id}")).child(
                InteractiveText::new(
                    ("ai-words", id),
                    StyledText::new(text).with_highlights(styles),
                )
                .on_click(
                    ranges,
                    cx.processor(move |app, i: usize, w, cx| app.handle(Ai(actions[i]), w, cx)),
                ),
            ),
        )
    }
}
