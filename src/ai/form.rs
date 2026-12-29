use super::models::Catalog;
use super::{client, Config};
use crate::{preferences::Category, Workspace};
use gpui::*;
use gpui_component::input::{InputEvent, InputState};

pub struct Form {
    pub url: Entity<InputState>,
    pub model: Entity<InputState>,
    pub key: Entity<InputState>,
    pub forget: bool,
    pub(super) catalog: Catalog,
    session: Option<(String, String)>,
    saving: bool,
    _url_change: Subscription,
    _key_change: Subscription,
}

pub enum KeyEdit {
    Set(String, String),
    Delete(String),
}

fn password(w: &mut Window, cx: &mut Context<Workspace>) -> (Entity<InputState>, Subscription) {
    let key = cx.new(|cx| {
        InputState::new(w, cx)
            .masked(true)
            .validate(|v, _| v.bytes().all(|b| b.is_ascii_graphic()))
    });
    let sub = cx.subscribe(&key, |app, _, event: &InputEvent, cx| match event {
        InputEvent::Change => app.fetch_models(false, cx),
        InputEvent::PressEnter { .. } => app.fetch_models(true, cx),
        _ => {}
    });
    (key, sub)
}

impl Form {
    pub fn new(config: &Config, w: &mut Window, cx: &mut Context<Workspace>) -> Self {
        let url = cx.new(|cx| InputState::new(w, cx).default_value(config.base_url.clone()));
        let model = cx.new(|cx| InputState::new(w, cx).default_value(config.model.clone()));
        let sub = cx.subscribe_in(&url, w, |app, _, event: &InputEvent, w, cx| {
            if matches!(event, InputEvent::Change) {
                // Discard the previous input's undo stack as well as its visible value.
                app.ai_form.clear_key(w, cx);
                app.fetch_models(false, cx);
            }
        });
        let (key, key_change) = password(w, cx);
        Self {
            url,
            model,
            key,
            catalog: Catalog::new(w, cx),
            forget: false,
            session: None,
            saving: false,
            _url_change: sub,
            _key_change: key_change,
        }
    }

    pub fn clear_key(&mut self, w: &mut Window, cx: &mut Context<Workspace>) {
        (self.key, self._key_change) = password(w, cx);
        self.forget = false;
    }

    pub fn reset(&mut self, config: &Config, w: &mut Window, cx: &mut Context<Workspace>) {
        self.url
            .update(cx, |e, cx| e.set_value(config.base_url.clone(), w, cx));
        self.model
            .update(cx, |e, cx| e.set_value(config.model.clone(), w, cx));
        self.clear_key(w, cx);
    }

    pub fn credentials(
        &self,
        config: &Config,
        cx: &App,
    ) -> Result<Task<Result<Option<String>, &'static str>>, &'static str> {
        let url = client::endpoint(&config.base_url)?;
        if !config.keyed_urls.contains(url.as_str()) {
            return if client::local(&url) {
                Ok(Task::ready(Ok(None)))
            } else {
                Err(client::MISSING_KEY)
            };
        }
        let id = format!("AuroraTex AI {url}");
        if let Some((_, key)) = self.session.as_ref().filter(|(service, _)| service == &id) {
            return Ok(Task::ready(Ok(Some(key.clone()))));
        }
        let read = cx.read_credentials(&id);
        Ok(cx.background_executor().spawn(async move {
            let (_, bytes) = read.await.ok().flatten().ok_or(client::MISSING_KEY)?;
            String::from_utf8(bytes)
                .map(Some)
                .map_err(|_| client::MISSING_KEY)
        }))
    }
}

impl Workspace {
    pub fn read_ai_settings(&mut self, cx: &App) -> anyhow::Result<Option<KeyEdit>> {
        if !self.draft.ai.enabled {
            // Disabling must work even with an unfinished URL or a locked keychain.
            self.draft.ai = self.settings.ai.clone();
            self.draft.ai.enabled = false;
            return Ok(None);
        }
        let base_url = self
            .ai_form
            .url
            .read(cx)
            .value()
            .trim()
            .trim_end_matches('/')
            .to_string();
        let model = self.ai_form.model.read(cx).value().trim().to_string();
        let key = self.ai_form.key.read(cx).value();
        let url = client::endpoint(&base_url).map_err(|msg| {
            self.category = Category::Ai;
            anyhow::anyhow!("{}", self.tr(msg))
        })?;
        let id = format!("AuroraTex AI {url}");
        let mut keyed_urls = self.settings.ai.keyed_urls.clone();
        let edit = if self.ai_form.forget && keyed_urls.remove(url.as_str()) {
            Some(KeyEdit::Delete(id))
        } else if !key.is_empty() {
            keyed_urls.insert(url.to_string());
            Some(KeyEdit::Set(id, key.to_string()))
        } else {
            None
        };
        if edit.is_some() && self.ai_form.saving {
            anyhow::bail!("请等待钥匙串操作完成。");
        }
        self.draft.ai = Config {
            enabled: true,
            base_url,
            model,
            keyed_urls,
        };
        Ok(edit)
    }

    pub fn apply_ai_key(&mut self, edit: Option<KeyEdit>, w: &mut Window, cx: &mut Context<Self>) {
        let Some(edit) = edit else { return };
        self.ai_form.clear_key(w, cx);
        let deleting = matches!(edit, KeyEdit::Delete(_));
        let job = match edit {
            KeyEdit::Set(id, key) => {
                let write = cx.write_credentials(&id, "AuroraTex", key.as_bytes());
                self.ai_form.session = Some((id, key));
                write
            }
            KeyEdit::Delete(id) => {
                self.ai_form.session = None;
                cx.delete_credentials(&id)
            }
        };
        self.ai_form.saving = true;
        self.settings_notice = Some("正在更新系统钥匙串…".into());
        cx.spawn(async move |this, cx| {
            let ok = job.await.is_ok();
            let _ = this.update(cx, |app, cx| {
                app.ai_form.saving = false;
                app.settings_notice = Some(
                    match (ok, deleting) {
                        (true, true) => "已移除此地址的 API Key。",
                        (true, false) => "API Key 已保存到系统钥匙串。",
                        (false, true) => "移除失败，请检查系统钥匙串。",
                        (false, false) => "钥匙串不可用，API Key 仅本次运行有效。",
                    }
                    .into(),
                );
                cx.notify();
            });
        })
        .detach();
    }
}
