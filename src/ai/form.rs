use super::{client, models::Catalog, profiles::Profile, Config};
use crate::{preferences::Category, Workspace};
use gpui::*;
use gpui_component::input::{InputEvent, InputState};
use std::collections::HashMap;

pub struct Form {
    pub entries: Vec<Fields>,
    pub scroll: ScrollHandle,
    pub confirm_delete: bool,
    pub(super) catalog: Catalog,
    session: HashMap<String, String>,
    saving: bool,
}

// Independent input entities also keep password undo histories separate.
// Draft secrets are never cloned into Settings, including before Apply.
pub struct Fields {
    pub name: Entity<InputState>,
    pub url: Entity<InputState>,
    pub model: Entity<InputState>,
    pub key: Entity<InputState>,
    pub forget: bool,
    _url_change: Subscription,
    _key_change: Subscription,
    _name_change: Subscription,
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
    let sub = cx.subscribe(&key, |app, source, event: &InputEvent, cx| {
        if !app.ai_settings_visible() || app.ai_fields().key != source {
            return;
        }
        match event {
            InputEvent::Change => app.fetch_models(false, cx),
            InputEvent::PressEnter { .. } => app.fetch_models(true, cx),
            _ => {}
        }
    });
    (key, sub)
}

impl Fields {
    pub fn new(profile: &Profile, w: &mut Window, cx: &mut Context<Workspace>) -> Self {
        let name = cx.new(|cx| InputState::new(w, cx).default_value(profile.name.clone()));
        let name_change = cx.subscribe(&name, |_, _, _: &InputEvent, cx| cx.notify());
        let url = cx.new(|cx| InputState::new(w, cx).default_value(profile.base_url.clone()));
        let model = cx.new(|cx| InputState::new(w, cx).default_value(profile.model.clone()));
        let sub = cx.subscribe_in(&url, w, |app, source, event: &InputEvent, w, cx| {
            if matches!(event, InputEvent::Change) {
                let Some(i) = app
                    .ai_form
                    .entries
                    .iter()
                    .position(|fields| fields.url == *source)
                else {
                    return;
                };
                app.ai_form.entries[i].clear_key(w, cx);
                if i == app.draft.ai.active {
                    app.fetch_models(false, cx);
                }
            }
        });
        let (key, key_change) = password(w, cx);
        Self {
            name,
            url,
            model,
            key,
            forget: false,
            _url_change: sub,
            _key_change: key_change,
            _name_change: name_change,
        }
    }

    pub fn clear_key(&mut self, w: &mut Window, cx: &mut Context<Workspace>) {
        (self.key, self._key_change) = password(w, cx);
        self.forget = false;
    }
}

impl Form {
    pub fn new(w: &mut Window, cx: &mut Context<Workspace>) -> Self {
        Self {
            entries: Vec::new(),
            scroll: ScrollHandle::new(),
            confirm_delete: false,
            catalog: Catalog::new(w, cx),
            session: HashMap::new(),
            saving: false,
        }
    }

    pub fn reset(&mut self, config: &Config, w: &mut Window, cx: &mut Context<Workspace>) {
        self.scroll = ScrollHandle::new();
        self.entries = config
            .profiles
            .iter()
            .map(|p| Fields::new(p, w, cx))
            .collect();
        self.confirm_delete = false;
    }

    pub fn credentials(
        &self,
        profile: &Profile,
        cx: &App,
    ) -> Result<Task<Result<Option<String>, &'static str>>, &'static str> {
        let url = client::endpoint(&profile.base_url)?;
        if !profile.keyed_urls.contains(url.as_str()) {
            return if client::local(&url) {
                Ok(Task::ready(Ok(None)))
            } else {
                Err(client::MISSING_KEY)
            };
        }
        let id = profile.service(url.as_str());
        if let Some(key) = self.session.get(&id) {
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
    pub fn read_ai_settings(&mut self, cx: &mut Context<Self>) -> anyhow::Result<Vec<KeyEdit>> {
        if !self.draft.ai.enabled {
            self.draft.ai = self.settings.ai.clone();
            self.draft.ai.enabled = false;
            return Ok(Vec::new());
        }
        let mut edits = Vec::new();
        let mut profiles = self.draft.ai.profiles.clone();
        for (i, (profile, fields)) in profiles.iter_mut().zip(&self.ai_form.entries).enumerate() {
            profile.name = fields.name.read(cx).value().trim().to_owned();
            profile.base_url = fields
                .url
                .read(cx)
                .value()
                .trim()
                .trim_end_matches('/')
                .to_owned();
            profile.model = fields.model.read(cx).value().trim().to_owned();
            let url = match client::endpoint(&profile.base_url) {
                Ok(url) => url.to_string(),
                Err(msg) => {
                    self.category = Category::Ai;
                    self.draft.ai.active = i;
                    self.ai_form.confirm_delete = false;
                    self.fetch_models(false, cx);
                    anyhow::bail!("{}", self.tr(msg));
                }
            };
            let key = fields.key.read(cx).value();
            if fields.forget {
                if profile.keyed_urls.remove(&url) {
                    edits.push(KeyEdit::Delete(profile.service(&url)));
                }
            } else if !key.is_empty() {
                edits.push(KeyEdit::Set(profile.service(&url), key.to_string()));
                profile.keyed_urls.insert(url);
            }
        }
        for old in &self.settings.ai.profiles {
            if !profiles.iter().any(|p| p.id == old.id) {
                edits.extend(
                    old.keyed_urls
                        .iter()
                        .map(|url| KeyEdit::Delete(old.service(url))),
                );
            }
        }
        if !edits.is_empty() && self.ai_form.saving {
            anyhow::bail!("请等待钥匙串操作完成。");
        }
        self.draft.ai.profiles = profiles;
        Ok(edits)
    }

    pub fn apply_ai_keys(&mut self, edits: Vec<KeyEdit>, w: &mut Window, cx: &mut Context<Self>) {
        self.ai_form.confirm_delete = false;
        if edits.is_empty() {
            return;
        }
        for fields in &mut self.ai_form.entries {
            fields.clear_key(w, cx);
        }
        let mut jobs = Vec::new();
        for edit in edits {
            let job = match edit {
                KeyEdit::Set(id, key) => {
                    let write = cx.write_credentials(&id, "AuroraTex", key.as_bytes());
                    self.ai_form.session.insert(id, key);
                    write
                }
                KeyEdit::Delete(id) => {
                    self.ai_form.session.remove(&id);
                    cx.delete_credentials(&id)
                }
            };
            jobs.push(job);
        }
        self.ai_form.saving = true;
        self.settings_notice = Some("正在更新系统钥匙串…".into());
        cx.spawn(async move |this, cx| {
            let mut ok = true;
            for job in jobs {
                ok &= job.await.is_ok();
            }
            let _ =
                this.update(cx, |app, cx| {
                    app.ai_form.saving = false;
                    app.settings_notice = Some(if ok {
                    "已更新系统钥匙串。"
                } else {
                    "部分密钥未能保存或移除，请检查系统钥匙串。未保存的新密钥仅本次运行有效。"
                }.into());
                    cx.notify();
                });
        })
        .detach();
    }
}
