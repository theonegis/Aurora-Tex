//! Each document owns its prompt, pending task and uncommitted proposal.
mod client;
mod form;
mod models;
mod panel;
mod profiles;
mod review;
#[cfg(test)]
mod tests;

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
const CHANGED: &str = "文稿已变化。请拒绝剩余建议，再重新生成。";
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
            Step(direction) => {
                if let Some(review) = &mut self.assistant.review {
                    review.step(direction);
                }
            }
            Accept | Reject | AcceptAll | RejectAll => self.resolve_ai(
                matches!(action, Accept | AcceptAll),
                matches!(action, AcceptAll | RejectAll),
                w,
                cx,
            ),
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
        let format = self.format.info().0;
        let executor = cx.background_executor().clone();
        let profile = config.current().clone();
        let task = cx.spawn(async move |this, cx| {
            let result = executor
                .spawn(async_compat::Compat::new(async move {
                    let key = credentials.await?;
                    let reply = client::request(
                        &config,
                        key.as_deref(),
                        format,
                        &instruction,
                        &original[range.clone()],
                    )
                    .await?;
                    Ok(Review::new(original, range, &reply))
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

    fn resolve_ai(&mut self, accept: bool, all: bool, w: &mut Window, cx: &mut Context<Self>) {
        let Some(doc) = &mut self.active else { return };
        let ai = &mut doc.assistant;
        let Some(review) = &mut ai.review else { return };
        let editor = doc.editor.read(cx);
        if accept && editor.is_composing() {
            ai.notice = Some(COMPOSING);
            return;
        }
        if accept && editor.value().as_str() != review.expected() {
            ai.notice = Some(CHANGED);
            return;
        }
        let single =
            (accept && !all).then(|| (review.current_range(), review.current().after.clone()));
        review.resolve(accept, all);
        ai.page = Page::Changes;
        ai.notice = None;
        if accept {
            // Store only the affected text for a single edit, even in long manuscripts.
            doc.review = true;
            doc.editor.update(cx, |input, cx| {
                if let Some((range, replacement)) = single {
                    input.replace_bytes(range, &review.proposed[replacement], w, cx);
                } else {
                    input.replace_document(&review.expected(), w, cx);
                }
            });
        }
        if review.remaining() == 0 {
            ai.review = None;
            ai.notice = Some(if accept {
                "已接受修改，可撤销。请检查后手动保存。"
            } else {
                "已拒绝待审修改。"
            });
        }
        if accept {
            self.focus_work_area(w, cx);
        }
    }
}
