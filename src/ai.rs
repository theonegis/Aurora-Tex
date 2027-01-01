//! Each document owns its prompt, pending task and uncommitted proposal.
mod client;
mod form;
mod models;
mod panel;
mod profiles;
mod review;
#[cfg(test)]
mod tests;
mod tokens;

use crate::{preferences::Category, Command, Workspace};
pub use client::{LM_STUDIO, OLLAMA, OPENAI};
pub use form::Form;
use gpui::{AppContext, Context, Entity, Focusable, Task, Window};
use gpui_component::input::InputState;
pub use profiles::Config;
use review::Review;

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Page {
    #[default]
    Changes,
    Original,
    Proposed,
    Columns,
    Final,
}

#[derive(Clone, Copy)]
pub enum Action {
    Toggle,
    Open,
    Configure,
    Enable,
    AddProfile,
    SelectProfile(usize),
    DeleteProfile,
    ConfirmDelete,
    UseProfile(usize),
    Preset(&'static str),
    Forget,
    TestConnection,
    ToggleModels,
    SelectModel(usize),
    Prompt(&'static str),
    Request(bool),
    Cancel,
    Show(Page),
    Step(isize),
    NextLatex,
    Choose(usize, bool),
    UndoDecision,
    ApplyReview,
    DiscardReview,
    Accept,
    Reject,
    AcceptAll,
    RejectAll,
}

// A different tab may switch profiles while this request is in flight.
struct Pending {
    profile: profiles::Profile,
    _task: Task<()>,
}

pub struct Assistant {
    pub open: bool,
    prompt: Entity<InputState>,
    pending: Option<Pending>,
    review: Option<Review>,
    page: Page,
    notice: Option<&'static str>,
}

impl Assistant {
    pub fn disable(&mut self) {
        self.pending = None;
        self.open = false;
    }

    pub fn has_work(&self) -> bool {
        self.pending.is_some() || self.review.is_some()
    }

    pub fn new(w: &mut Window, cx: &mut Context<Workspace>) -> Self {
        let prompt = cx.new(|cx| InputState::new(w, cx).multi_line(true).rows(4));
        Self {
            open: false,
            prompt,
            pending: None,
            review: None,
            page: Page::Changes,
            notice: None,
        }
    }
}

const POLISH: &str = "润色行文，保留原意和学术术语。";
const CHANGED: &str = "文稿已变化，无法应用。请放弃本轮，按最新文稿重新生成。";
const COMPOSING: &str = "请先完成输入法选词。";

impl Workspace {
    pub fn ai_action_available(&self, action: Action) -> bool {
        match action {
            Action::Configure => true,
            Action::Enable => self.preferences && self.category == Category::Ai,
            Action::UseProfile(index) => {
                self.settings.ai.enabled
                    && !self.preferences
                    && self.active.is_some()
                    && self.assistant.open
                    && !self.assistant.has_work()
                    && index < self.settings.ai.profiles.len()
            }
            Action::AddProfile
            | Action::SelectProfile(_)
            | Action::DeleteProfile
            | Action::ConfirmDelete
            | Action::Preset(_)
            | Action::Forget
            | Action::TestConnection
            | Action::ToggleModels
            | Action::SelectModel(_) => self.ai_settings_visible(),
            _ => self.active.is_some() && self.settings.ai.enabled && !self.preferences,
        }
    }

    pub fn handle_ai(&mut self, action: Action, w: &mut Window, cx: &mut Context<Self>) {
        use Action::*;
        match action {
            Toggle | Open => {
                self.assistant.open = matches!(action, Open) || !self.assistant.open;
                if !self.assistant.open {
                    self.focus_work_area(w, cx);
                } else if !self.assistant.has_work() {
                    if self.assistant.prompt.read(cx).value().is_empty() {
                        self.handle_ai(Prompt(POLISH), w, cx);
                    }
                    if self.settings.ai.current().model.is_empty() {
                        self.focus_work_area(w, cx);
                    } else {
                        self.assistant.prompt.read(cx).focus_handle(cx).focus(w);
                    }
                }
            }
            Configure => {
                if !self.preferences {
                    self.handle(Command::Preferences, w, cx);
                }
                self.handle(Command::Category(Category::Ai), w, cx);
            }
            Enable => {
                self.draft.ai.enabled = !self.draft.ai.enabled;
                if !self.draft.ai.enabled {
                    self.draft.ai = self.settings.ai.clone();
                    self.draft.ai.enabled = false;
                    self.ai_form.reset(&self.draft.ai, w, cx);
                    for doc in self.active.iter_mut().chain(&mut self.others) {
                        doc.assistant.pending = None;
                    }
                }
                self.settings_focus.focus(w);
            }
            AddProfile => self.add_profile(w, cx),
            SelectProfile(index) => self.select_profile(index, w, cx),
            DeleteProfile => self.ai_form.confirm_delete = !self.ai_form.confirm_delete,
            ConfirmDelete => self.delete_profile(w, cx),
            UseProfile(index) => {
                let mut next = self.settings.clone();
                next.ai.active = index;
                if next.save().is_ok() {
                    self.settings = next;
                    self.assistant.notice = None;
                } else {
                    self.assistant.notice = Some("无法保存配置，仍使用原配置。");
                }
            }
            Preset(base) => {
                if self.ai_fields().url.read(cx).value().as_str() != base {
                    self.ai_fields()
                        .url
                        .update(cx, |input, cx| input.set_value(base, w, cx));
                } else {
                    self.fetch_models(false, cx);
                }
                self.settings_focus.focus(w);
            }
            Forget => {
                let fields = &mut self.ai_form.entries[self.draft.ai.active];
                let forget = !fields.forget;
                fields.clear_key(w, cx);
                fields.forget = forget;
                self.fetch_models(false, cx);
            }
            TestConnection => self.fetch_models(true, cx),
            ToggleModels => self.toggle_models(w, cx),
            SelectModel(index) => self.select_model(index, w, cx),
            Prompt(instruction) => {
                let text = self.tr(instruction);
                self.assistant
                    .prompt
                    .update(cx, |e, cx| e.set_value(text, w, cx));
            }
            Request(selection) => {
                if !self.assistant.has_work() {
                    self.assistant.notice = self.request_ai(selection, cx).err();
                    if self.assistant.pending.is_some() {
                        self.focus_work_area(w, cx);
                    }
                }
            }
            Cancel => {
                // Dropping the GPUI task also drops the in-flight request future.
                self.assistant.pending = None;
                self.assistant.notice = Some("已取消请求。");
            }
            Show(page) => self.assistant.page = page,
            ApplyReview => self.apply_review(w, cx),
            DiscardReview => {
                self.assistant.review = None;
                self.assistant.notice = None;
            }
            _ => {
                let ai = &mut self.assistant;
                let Some(review) = &mut ai.review else { return };
                match action {
                    Step(direction) => review.step(direction, false),
                    NextLatex => review.step(1, true),
                    UndoDecision => review.undo(),
                    Choose(index, accept) => {
                        if !review
                            .changes
                            .get(index)
                            .is_some_and(|c| c.accepted.is_none())
                        {
                            return;
                        }
                        review.index = index;
                        review.decide(accept, false);
                    }
                    Accept | Reject | AcceptAll | RejectAll => review.decide(
                        matches!(action, Accept | AcceptAll),
                        matches!(action, AcceptAll | RejectAll),
                    ),
                    _ => unreachable!(),
                }
                ai.notice = None;
                if review.remaining() == 0 {
                    ai.page = Page::Final;
                } else if !matches!(ai.page, Page::Changes | Page::Columns) {
                    ai.page = Page::Changes;
                }
            }
        }
    }

    fn request_ai(&mut self, selection: bool, cx: &mut Context<Self>) -> Result<(), &'static str> {
        if !self.settings.ai.enabled {
            return Err("AI 写作已关闭。");
        }
        let input = self.assistant.prompt.read(cx);
        let editor = self.editor.read(cx);
        if editor.is_composing() || input.is_composing() {
            return Err(COMPOSING);
        }
        let config = self.settings.ai.clone();
        if config.current().model.trim().is_empty() {
            return Err("请先设置模型名称。");
        }
        let instruction = input.value().trim().to_string();
        if instruction.is_empty() {
            return Err("请输入修改要求。");
        }
        let original = editor.value().to_string();
        let selected = editor.selected_byte_range();
        // Never expand a previously displayed selection to the whole file on a stale click.
        if selection == selected.is_empty() {
            return Err("选区已变化，请确认发送范围。");
        }
        let range = if selection {
            selected
        } else {
            0..original.len()
        };
        if original[range.clone()].trim().is_empty() {
            return Err("请先输入或选择需要修改的文字。");
        }
        if range.len() > 128 * 1024 {
            return Err("内容超过 128 KiB，请选择较短的段落。");
        }

        let credentials = self.ai_form.credentials(config.current(), cx)?;
        let id = self.id;
        let format = self.format;
        let executor = cx.background_executor().clone();
        let profile = config.current().clone();
        let task = cx.spawn(async move |this, cx| {
            let result = executor
                .spawn(async_compat::Compat::new(async move {
                    let key = credentials.await?;
                    let reply = client::request(
                        &config,
                        key.as_deref(),
                        format.info().0,
                        &instruction,
                        &original[range.clone()],
                    )
                    .await?;
                    Ok(Review::compare(
                        original,
                        range,
                        &reply,
                        format == crate::Format::Latex,
                    ))
                }))
                .await;
            let _ = this.update(cx, |app, cx| {
                app.finish_ai(id, result);
                cx.notify();
            });
        });
        self.assistant.pending = Some(Pending {
            profile,
            _task: task,
        });
        Ok(())
    }

    fn finish_ai(&mut self, id: usize, result: Result<Review, &'static str>) {
        if !self.settings.ai.enabled {
            return;
        }
        self.for_document(id, |app, _| {
            let ai = &mut app.assistant;
            ai.pending = None;
            ai.page = Page::Changes;
            ai.notice = match result {
                Ok(review) if review.remaining() == 0 => Some("AI 未提出修改。"),
                Ok(review) => {
                    ai.review = Some(review);
                    None
                }
                Err(message) => Some(message),
            };
        });
    }

    fn apply_review(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(doc) = &mut self.active else { return };
        let ai = &mut doc.assistant;
        let Some(review) = &ai.review else { return };
        if ai.page != Page::Final || review.remaining() != 0 {
            return;
        }
        let text = review.merged();
        let changed = text != review.original[review.range.clone()];
        if changed {
            let editor = doc.editor.read(cx);
            if editor.is_composing() {
                ai.notice = Some(COMPOSING);
                return;
            }
            if editor.value().as_str() != review.original {
                ai.notice = Some(CHANGED);
                return;
            }
            doc.review = true;
            doc.editor.update(cx, |input, cx| {
                input.replace_bytes(review.range.clone(), &text, w, cx);
            });
        }
        ai.review = None;
        ai.notice = Some(if changed {
            "已应用修改，可一次撤销。请检查后手动保存。"
        } else {
            "已结束审阅，文稿未修改。"
        });
        self.focus_work_area(w, cx);
    }
}
