//! Keep crash snapshots independent of whether the user allows writing source files.
use super::*;
use anyhow::{Context as _, Result};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Draft {
    name: String,
    extension: String,
    text: String,
    original: Option<PathBuf>,
}

pub struct Store {
    folder: PathBuf,
    _lock: fs::File,
    elapsed: u16,
    backup_elapsed: u8,
    task: Option<Task<()>>,
}
impl Store {
    fn open(base: &Path) -> Result<Self> {
        fs::create_dir_all(base)?;
        let temp = tempfile::Builder::new()
            .prefix("session-")
            .tempdir_in(base)?;
        let lock = fs::File::create(temp.path().join("active"))?;
        lock.try_lock()?;
        Ok(Self {
            folder: temp.keep(),
            _lock: lock,
            elapsed: 0,
            backup_elapsed: 0,
            task: None,
        })
    }
    fn file(&self, id: usize) -> PathBuf {
        self.folder.join(format!("{id}.json"))
    }
    pub fn forget(&self, id: usize) {
        let _ = fs::remove_file(self.file(id));
    }
    fn pending(&self, mut restore: impl FnMut(Draft) -> Result<()>) -> Result<()> {
        let base = self.folder.parent().unwrap();
        for item in fs::read_dir(base)? {
            let entry = item?;
            let dir = entry.path();
            if dir == self.folder
                || !entry.file_type()?.is_dir()
                || !entry.file_name().to_string_lossy().starts_with("session-")
            {
                continue;
            }
            let Ok(lock) = fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(dir.join("active"))
            else {
                continue;
            };
            if lock.try_lock().is_err() {
                continue;
            }
            for file in fs::read_dir(&dir)? {
                let file = file?;
                let path = file.path();
                if !file.file_type()?.is_file() || path.extension().is_none_or(|e| e != "json") {
                    continue;
                }
                let Ok(draft) = serde_json::from_slice::<Draft>(&fs::read(&path)?) else {
                    continue;
                };
                if !draft
                    .original
                    .as_ref()
                    .and_then(|p| fs::read_to_string(p).ok())
                    .is_some_and(|s| s == draft.text)
                {
                    restore(draft)?;
                }
                fs::remove_file(path)?;
            }
            drop(lock);
            if fs::read_dir(&dir)?.count() == 1 {
                let _ = fs::remove_file(dir.join("active"));
                let _ = fs::remove_dir(dir);
            }
        }
        Ok(())
    }
    fn snapshot(&self, doc: &Document, text: &str, app: &Workspace) -> Result<()> {
        let draft = Draft {
            name: doc.recovered.clone().unwrap_or_else(|| doc.name(app)),
            extension: doc.format.info().1.into(),
            text: text.into(),
            original: doc.path.clone(),
        };
        write_atomic(&self.file(doc.id), &serde_json::to_vec(&draft)?)
    }
}

pub fn save_unchanged(path: &Path, baseline: &str, text: &str) -> Result<()> {
    let meta = fs::symlink_metadata(path)?;
    anyhow::ensure!(
        meta.is_file() && !meta.permissions().readonly() && fs::read(path)? == baseline.as_bytes(),
        "file changed or read-only"
    );
    let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    file.write_all(text.as_bytes())?;
    file.as_file().set_permissions(meta.permissions())?;
    file.as_file().sync_all()?;
    anyhow::ensure!(fs::read(path)? == baseline.as_bytes(), "file changed");
    file.persist(path)?;
    Ok(())
}

impl Workspace {
    pub fn confirm_exit(&self, cx: &App) -> bool {
        self.confirm_exit_with(|d| d.confirm(self, cx))
    }
    fn confirm_exit_with(&self, confirm: impl FnMut(&Document) -> bool) -> bool {
        if !self.documents().all(confirm) {
            return false;
        }
        if let Some(store) = &self.recovery {
            for doc in self.documents() {
                store.forget(doc.id)
            }
        }
        true
    }
    pub fn start_recovery(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        let base = dirs::data_local_dir()
            .context("Recovery directory unavailable")?
            .join("AuroraTex/recovery");
        self.start_recovery_in(&base, w, cx)
    }
    fn start_recovery_in(
        &mut self,
        base: &Path,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        let mut store = Store::open(base)?;
        store.task = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            if this.update(cx, |app, cx| app.tick_storage(cx)).is_err() {
                break;
            }
        }));
        let result = store.pending(|draft| {
            let f = Format::detect(Path::new(&format!("draft.{}", draft.extension)))
                .context("Unknown draft type")?;
            let id = self.next_id;
            // Recover into an untitled buffer. Do not execute TeX or overwrite a changed original.
            let mut doc = Document::new(id, None, f, draft.text.clone(), w, &self.settings, cx);
            doc.recovered = Some(draft.name);
            doc.status = self.tr("已恢复草稿，请另存为").into();
            store.snapshot(&doc, &draft.text, self)?;
            self.next_id += 1;
            self.activate_new(doc, w, cx);
            Ok(())
        });
        self.recovery = Some(store);
        result
    }
    pub fn tick_storage(&mut self, cx: &mut Context<Self>) {
        let Some(store) = self.recovery.as_mut() else {
            return;
        };
        store.elapsed += 1;
        let save = store.elapsed >= self.settings.save_interval;
        if save {
            store.elapsed = 0;
        }
        store.backup_elapsed += 1;
        let backup = store.backup_elapsed >= 5;
        if backup {
            store.backup_elapsed = 0;
        }
        if !backup && !(save && self.settings.autosave) {
            return;
        }
        let ids = self.documents().map(|d| d.id).collect::<Vec<_>>();
        for id in ids {
            self.for_document(id, |app, _| {
                if app.editor.read(cx).is_composing() {
                    return;
                }
                let may_save = save && app.settings.autosave && app.path.is_some() && !app.review;
                if !may_save && (!backup || app.snapshot_revision == Some(app.revision)) {
                    return;
                }
                if app.snapshot_revision == Some(app.revision) && !app.dirty(cx) {
                    return;
                }
                let text = app.editor.read(cx).value().to_string();
                let store = app.recovery.as_ref().unwrap();
                if text == app.saved && app.recovered.is_none() {
                    store.forget(id);
                    app.snapshot_revision = Some(app.revision);
                    return;
                }
                if may_save && save_unchanged(app.path.as_ref().unwrap(), &app.saved, &text).is_ok()
                {
                    store.forget(id);
                    app.saved = text;
                    app.snapshot_revision = Some(app.revision);
                    app.status = "已自动保存".into();
                    cx.notify();
                    return;
                }
                if store.snapshot(app, &text, app).is_err() {
                    app.status = "恢复草稿写入失败，请手动保存".into();
                } else {
                    app.snapshot_revision = Some(app.revision);
                    if may_save {
                        app.review = true;
                        app.status = "原文件发生变化或不可写，已保留草稿".into();
                    }
                }
                cx.notify();
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Store;
    use crate::{Format, Root, Workspace};
    use gpui::{AppContext, TestAppContext};
    use std::fs;

    #[gpui::test]
    fn only_recover_actual_drafts_into_an_empty_window(cx: &mut TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let draft = super::Draft {
            name: "草稿.tex".into(),
            extension: "tex".into(),
            text: "未保存的内容".into(),
            original: None,
        };
        fs::write(store.file(1), serde_json::to_vec(&draft).unwrap()).unwrap();
        drop(store);
        cx.update(gpui_component::init);
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            app.update(cx, |app, cx| {
                app.settings.latex_auto = true;
                app.start_recovery_in(dir.path(), w, cx).unwrap();
                assert_eq!(app.documents().count(), 1);
                assert_eq!(app.recovered.as_ref(), Some(&draft.name));
                assert_eq!(app.editor.read(cx).value().as_str(), draft.text);
                assert!(app.dirty(cx) && !app.busy && app.timer.is_none());
            });
            Root::new(app, w, cx)
        });
        cx.run_until_parked();
    }

    #[gpui::test]
    fn timed_save_and_crash_recovery(cx: &mut TestAppContext) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("稿.tex");
        fs::write(&path, "original").unwrap();
        let base = dir.path().join("recovery");
        cx.update(gpui_component::init);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.recovery = Some(Store::open(&base).unwrap());
                app.settings.save_interval = 2;
                app.settings.autosave = true;
                app.settings.latex_auto = false;
                app.open(path.clone(), w, cx).unwrap();
                app.editor
                    .update(cx, |e, cx| e.replace_document("保存测试", w, cx));
            })
        });
        cx.run_until_parked();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.tick_storage(cx);
                assert_eq!(fs::read_to_string(&path).unwrap(), "original");
                app.tick_storage(cx);
                assert_eq!(fs::read_to_string(&path).unwrap(), "保存测试");
                assert!(!app.dirty(cx));
                app.editor
                    .update(cx, |e, cx| e.replace_document("local", w, cx));
                fs::write(&path, "external").unwrap();
                app.load(None, Format::Latex, String::new(), w, cx);
                app.editor
                    .update(cx, |e, cx| e.replace_document("未命名草稿", w, cx));
            })
        });
        cx.run_until_parked();
        cx.update(|_, cx| {
            view.update(cx, |app, cx| {
                for _ in 0..5 {
                    app.tick_storage(cx);
                }
                assert_eq!(fs::read_to_string(&path).unwrap(), "external");
                // Cancel on the background tab after agreeing to discard the active one.
                // Both drafts must still be recoverable.
                let mut prompts = 0;
                assert!(!app.confirm_exit_with(|doc| {
                    if !doc.dirty(cx) {
                        return true;
                    }
                    prompts += 1;
                    doc.id == app.id
                }));
                assert_eq!(prompts, 2);
                let observer = Store::open(&base).unwrap();
                observer.pending(|_| panic!("active session")).unwrap();
                drop(app.recovery.take());
                let mut found = vec![];
                observer
                    .pending(|d| {
                        found.push(d.text);
                        Ok(())
                    })
                    .unwrap();
                found.sort();
                assert_eq!(found, ["local", "未命名草稿"]);
                observer.pending(|_| panic!("already restored")).unwrap();
            })
        });
    }
}
