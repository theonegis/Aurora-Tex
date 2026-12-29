//! Model discovery uses only the draft provider and its own credentials.
use super::{client, Action};
use crate::{
    header::glyph,
    preferences::Category,
    view::{column, row},
    Command, Workspace,
};
use gpui::{prelude::FluentBuilder, *};
use gpui_component::input::{Input, InputEvent, InputState};
use std::{ops::Range, time::Duration};

pub(super) struct Catalog {
    pub(super) result: Option<Result<Vec<String>, &'static str>>,
    job: Option<Task<()>>,
    filter: Entity<InputState>,
    open: bool,
}

impl Catalog {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Workspace>) -> Self {
        let filter = cx.new(|cx| InputState::new(w, cx));
        cx.subscribe_in(
            &filter,
            w,
            |app, _, event: &InputEvent, w, cx| match event {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } if app.ai_form.catalog.open => {
                    if let Some(index) = app.ai_form.catalog.filtered(cx).first() {
                        app.handle(Command::Ai(Action::SelectModel(*index)), w, cx);
                    }
                }
                _ => {}
            },
        )
        .detach();
        Self {
            result: None,
            job: None,
            filter,
            open: false,
        }
    }

    fn models(&self) -> &[String] {
        match &self.result {
            Some(Ok(ids)) => ids,
            _ => &[],
        }
    }

    fn filtered(&self, cx: &App) -> Vec<usize> {
        let query = self.filter.read(cx).value().trim().to_lowercase();
        self.models()
            .iter()
            .enumerate()
            .filter(|(_, id)| query.is_empty() || id.to_lowercase().contains(&query))
            .map(|(i, _)| i)
            .collect()
    }
}

impl Workspace {
    pub fn ai_settings_visible(&self) -> bool {
        self.preferences && self.category == Category::Ai && self.draft.ai.enabled
    }

    pub fn fetch_models(&mut self, immediate: bool, cx: &mut Context<Self>) {
        // Dropping the task cancels both the debounce timer and the continuation
        // that would publish a stale result after an address or key change.
        let catalog = &mut self.ai_form.catalog;
        catalog.job = None;
        catalog.result = None;
        catalog.open = false;
        cx.notify();
        if !self.ai_settings_visible() {
            return;
        }
        self.ai_form.catalog.job = Some(cx.spawn(async move |this, cx| {
            if !immediate {
                cx.background_executor()
                    .timer(Duration::from_millis(650))
                    .await;
            }
            let Ok(Some((base, credentials))) = this.update(cx, |app, cx| {
                if !app.ai_settings_visible() {
                    return None;
                }
                let form = app.ai_fields();
                let mut config = app.draft.ai.current().clone();
                config.base_url = form.url.read(cx).value().trim().to_string();
                if form.forget {
                    config.keyed_urls.clear();
                }
                let key = form.key.read(cx).value();
                let credentials = if !key.is_empty() && !form.forget {
                    Ok(Task::ready(Ok(Some(key.to_string()))))
                } else {
                    app.ai_form.credentials(&config, cx)
                };
                Some((config.base_url, credentials))
            }) else {
                return;
            };
            let credentials = credentials.unwrap_or_else(|err| Task::ready(Err(err)));
            let result = match credentials.await {
                Ok(key) => {
                    cx.background_executor()
                        .spawn(async_compat::Compat::new(async move {
                            client::models(&base, key.as_deref()).await
                        }))
                        .await
                }
                Err(error) => Err(error),
            };
            let _ = this.update(cx, |app, cx| {
                let catalog = &mut app.ai_form.catalog;
                catalog.job = None;
                catalog.result = Some(result);
                cx.notify();
            });
        }));
    }

    pub fn close_models(&mut self) -> bool {
        std::mem::take(&mut self.ai_form.catalog.open)
    }

    pub(super) fn toggle_models(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let catalog = &mut self.ai_form.catalog;
        catalog.open = !catalog.open && !catalog.models().is_empty();
        if catalog.open {
            self.ai_form.scroll.scroll_to_bottom();
            catalog.filter.update(cx, |e, cx| {
                e.set_value("", w, cx);
                e.focus(w, cx);
            });
        } else {
            self.settings_focus.focus(w);
        }
    }

    pub(super) fn select_model(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        let catalog = &mut self.ai_form.catalog;
        let Some(id) = catalog.models().get(index).cloned() else {
            return;
        };
        catalog.open = false;
        self.ai_fields()
            .model
            .update(cx, |e, cx| e.set_value(id, w, cx));
        self.settings_focus.focus(w);
    }

    pub fn connection_controls(&self, cx: &Context<Self>) -> Div {
        let catalog = &self.ai_form.catalog;
        let (icon, color, message) = match &catalog.result {
            Some(Ok(ids)) => {
                let text = if ids.is_empty() {
                    self.tr("连接成功，服务未返回可用模型。").to_owned()
                } else if self.draft.english {
                    format!("Connected · {} models", ids.len())
                } else {
                    format!("连接成功 · {} 个模型", ids.len())
                };
                ("tabler/circle-check", rgb(0x299863), text)
            }
            Some(Err(client::MISSING_KEY)) => (
                "tabler/info-circle",
                self.muted_ink(),
                self.tr(client::MISSING_KEY).to_owned(),
            ),
            Some(Err(msg)) => (
                "tabler/alert-circle",
                rgb(0xd45153),
                self.tr(msg).to_owned(),
            ),
            None => (
                "tabler/loader-2",
                self.muted_ink(),
                self.tr("正在获取模型列表…").to_owned(),
            ),
        };
        row()
            .gap_3()
            .child(
                self.button(
                    "ai-test",
                    "测试连接",
                    Command::Ai(Action::TestConnection),
                    false,
                    cx,
                )
                .debug_selector(|| "ai-test".into())
                .text_sm()
                .flex_shrink_0(),
            )
            .child(glyph(icon, 17., color))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_sm()
                    .text_color(self.icon_ink())
                    .child(message),
            )
    }

    pub fn model_picker(&self, cx: &Context<Self>) -> Div {
        let catalog = &self.ai_form.catalog;
        let field = row()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&self.ai_fields().model)),
            )
            .when(!catalog.models().is_empty(), |v| {
                v.child(
                    self.button(
                        "ai-models",
                        "选择模型",
                        Command::Ai(Action::ToggleModels),
                        false,
                        cx,
                    )
                    .debug_selector(|| "ai-models".into())
                    .text_sm()
                    .flex_shrink_0()
                    .child(glyph(
                        if catalog.open {
                            "tabler/chevron-up"
                        } else {
                            "tabler/chevron-down"
                        },
                        15.,
                        self.icon_ink(),
                    )),
                )
            });
        let mut block = column().gap_2().flex_shrink_0().child(field);
        if !catalog.open {
            return block;
        }
        let ids = catalog.filtered(cx);
        let count = ids.len();
        block = block.child(
            row()
                .child(glyph("tabler/search", 17., self.muted_ink()))
                .child(self.tr("搜索模型"))
                .child(div().flex_1().min_w_0().child(Input::new(&catalog.filter))),
        );
        if count == 0 {
            return block.child(
                div()
                    .text_sm()
                    .text_color(self.muted_ink())
                    .child(self.tr("没有匹配的模型")),
            );
        }
        let hover = self.hover_fill();
        let accent = self.draft.header_accent();
        let selected = self.ai_fields().model.read(cx).value();
        let list = uniform_list(
            "ai-model-list",
            count,
            cx.processor(move |app, range: Range<usize>, _, cx| {
                range
                    .filter_map(|i| {
                        let index = *ids.get(i)?;
                        let id = app.ai_form.catalog.models().get(index)?.clone();
                        let checked = selected.as_str() == id;
                        Some(
                            row()
                                .id(("ai-model", index))
                                .debug_selector(move || format!("ai-model-{index}").into())
                                .h(px(32.))
                                .px_2()
                                .rounded_md()
                                .cursor_pointer()
                                .hover(move |v| v.bg(hover))
                                .when(checked, |v| v.text_color(accent).bg(app.tint()))
                                .child(div().flex_1().min_w_0().truncate().child(id))
                                .when(checked, |v| v.child(glyph("tabler/check", 16., accent)))
                                .on_click(cx.listener(move |app, _, w, cx| {
                                    app.handle(Command::Ai(Action::SelectModel(index)), w, cx)
                                })),
                        )
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .h(px(count.min(5) as f32 * 32.))
        .w_full();
        block.child(
            div()
                .id("ai-options")
                .flex_shrink_0()
                .p_1()
                .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
                .border_1()
                .border_color(self.line())
                .rounded(px(8.))
                .child(list),
        )
    }
}
