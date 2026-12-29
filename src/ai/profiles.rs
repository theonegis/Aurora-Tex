//! Only profile metadata goes into preferences. A key is scoped to both the
//! immutable profile ID and the exact OpenAI-compatible endpoint.
use super::{client, form::Fields, Action, LM_STUDIO, OLLAMA, OPENAI};
use crate::{view::row, Command, Workspace};
use gpui::{prelude::FluentBuilder, *};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(from = "SavedConfig")]
pub struct Config {
    pub enabled: bool,
    pub active: usize,
    pub profiles: Vec<Profile>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SavedConfig {
    enabled: bool,
    active: usize,
    profiles: Vec<Profile>,
    #[serde(flatten)]
    legacy: Profile,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct Profile {
    pub id: Uuid,
    pub name: String,
    pub base_url: String,
    pub model: String,
    pub keyed_urls: BTreeSet<String>,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name: String::new(),
            base_url: OLLAMA.into(),
            model: String::new(),
            keyed_urls: BTreeSet::new(),
        }
    }
}

impl Profile {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            ..Self::default()
        }
    }

    pub fn has_key_for(&self, base: &str) -> bool {
        client::endpoint(base).is_ok_and(|url| self.keyed_urls.contains(url.as_str()))
    }

    pub fn service(&self, endpoint: &str) -> String {
        if self.id.is_nil() {
            // Preserve the original keychain address without reading or copying keys.
            format!("AuroraTex AI {endpoint}")
        } else {
            format!("AuroraTex AI {} {endpoint}", self.id)
        }
    }
}

impl From<SavedConfig> for Config {
    fn from(mut saved: SavedConfig) -> Self {
        if saved.profiles.is_empty() {
            saved.profiles.push(saved.legacy);
        }
        let mut seen = BTreeSet::new();
        for p in &mut saved.profiles {
            if !seen.insert(p.id) {
                p.id = Uuid::new_v4();
                p.keyed_urls.clear();
            }
        }
        Self {
            enabled: saved.enabled,
            active: saved.active.min(saved.profiles.len() - 1),
            profiles: saved.profiles,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: false,
            active: 0,
            profiles: vec![Profile::new()],
        }
    }
}

impl Config {
    pub fn current(&self) -> &Profile {
        &self.profiles[self.active]
    }
}

impl Workspace {
    pub fn ai_fields(&self) -> &Fields {
        &self.ai_form.entries[self.draft.ai.active]
    }

    pub(super) fn select_profile(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        if index >= self.draft.ai.profiles.len() {
            return;
        }
        self.ai_form.confirm_delete = false;
        self.draft.ai.active = index;
        self.settings_focus.focus(w);
        self.fetch_models(false, cx);
    }

    pub(super) fn add_profile(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let mut profile = Profile::new();
        let label = self.tr("配置");
        let mut n = self.draft.ai.profiles.len() + 1;
        while self
            .ai_form
            .entries
            .iter()
            .any(|e| e.name.read(cx).value().trim() == format!("{label} {n}"))
        {
            n += 1;
        }
        profile.name = format!("{label} {n}");
        self.ai_form.entries.push(Fields::new(&profile, w, cx));
        self.draft.ai.profiles.push(profile);
        self.select_profile(self.draft.ai.profiles.len() - 1, w, cx);
        self.ai_fields()
            .name
            .update(cx, |e, cx| e.select_bytes(0..e.value().len(), w, cx));
    }

    pub(super) fn delete_profile(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.ai_form.confirm_delete {
            return;
        }
        let i = self.draft.ai.active;
        self.ai_form.entries.remove(i);
        self.draft.ai.profiles.remove(i);
        if self.draft.ai.profiles.is_empty() {
            let profile = Profile::new();
            self.ai_form.entries.push(Fields::new(&profile, w, cx));
            self.draft.ai.profiles.push(profile);
        }
        self.select_profile(i.min(self.draft.ai.profiles.len() - 1), w, cx);
    }

    // In settings these select a draft. In the composer they immediately
    // switch the saved configuration without sending a request.
    pub fn profile_choices(&self, cx: &Context<Self>) -> Div {
        let editing = self.ai_settings_visible();
        let config = if editing {
            &self.draft.ai
        } else {
            &self.settings.ai
        };
        let accent = self.style_settings().header_accent();
        let hover = self.hover_fill();
        row()
            .flex_wrap()
            .gap_1()
            .children(config.profiles.iter().enumerate().map(|(i, p)| {
                let (name, base) = if editing {
                    let fields = &self.ai_form.entries[i];
                    (fields.name.read(cx).value(), fields.url.read(cx).value())
                } else {
                    (p.name.clone().into(), p.base_url.clone().into())
                };
                let title = if !name.trim().is_empty() {
                    name.trim().to_owned()
                } else {
                    match base.trim().trim_end_matches('/') {
                        OLLAMA => "Ollama".to_owned(),
                        LM_STUDIO => "LM Studio".to_owned(),
                        OPENAI => "OpenAI".to_owned(),
                        _ => client::endpoint(&base)
                            .ok()
                            .and_then(|u| u.host_str().map(str::to_owned))
                            .unwrap_or_else(|| format!("{} {}", self.tr("配置"), i + 1)),
                    }
                };
                let action = if editing {
                    Action::SelectProfile(i)
                } else {
                    Action::UseProfile(i)
                };
                let selected = i == config.active;
                row()
                    .id(("ai-profile", i))
                    .debug_selector(move || format!("ai-profile-{i}"))
                    .px_2()
                    .py_1()
                    .max_w(px(180.))
                    .rounded_md()
                    .text_sm()
                    .border_1()
                    .border_color(self.line())
                    .when_else(
                        selected,
                        |v| {
                            v.bg(self.tint())
                                .border_color(accent)
                                .text_color(accent)
                                .font_weight(FontWeight::SEMIBOLD)
                        },
                        |v| {
                            v.cursor_pointer()
                                .hover(move |v| v.bg(hover))
                                .on_click(cx.listener(move |app, _, w, cx| {
                                    app.handle(Command::Ai(action), w, cx)
                                }))
                        },
                    )
                    .child(div().min_w_0().truncate().child(title))
            }))
    }
}
