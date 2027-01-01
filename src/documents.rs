use super::*;
use gpui_component::input::TabSize;
pub fn indent(settings: &Settings) -> TabSize {
    TabSize {
        tab_size: settings.spaces,
        hard_tabs: false,
    }
}
pub struct Document {
    pub assistant: ai::Assistant,
    pub id: usize,
    pub headings: Vec<project::Heading>,
    pub issues: Vec<issues::Issue>,
    pub editor: Entity<InputState>,
    _subscription: Subscription,
    pub format: Format,
    pub latex_engine: Option<&'static str>,
    pub path: Option<PathBuf>,
    pub recovered: Option<String>,
    pub review: bool,
    pub snapshot_revision: Option<u64>,
    pub saved: String,
    pub revision: u64,
    pub busy: bool,
    pub exporting: bool,
    pub flow: markdown::Flow,
    pub preview: Option<Arc<Output>>,
    pub page: usize,
    pub images: Vec<(Arc<Image>, f32)>,
    pub linked: scroll::Linked,
    pub paper_scroll: ScrollHandle,
    pub zoom: i32,
    pub status: String,
    pub timer: Option<Task<()>>,
    pub queued: bool,
}
impl Document {
    pub fn new(
        id: usize,
        path: Option<PathBuf>,
        format: Format,
        saved: String,
        w: &mut Window,
        settings: &Settings,
        cx: &mut Context<Workspace>,
    ) -> Self {
        let (editor, subscription) = Workspace::input(w, cx, saved.clone(), format, id, settings);
        Self {
            assistant: ai::Assistant::new(w, cx),
            id,
            headings: project::headings(format, &saved),
            issues: vec![],
            editor,
            _subscription: subscription,
            format,
            latex_engine: None,
            path,
            recovered: None,
            review: false,
            snapshot_revision: Some(0),
            saved,
            revision: 0,
            busy: false,
            exporting: false,
            flow: Default::default(),
            preview: None,
            page: 0,
            images: vec![],
            linked: Default::default(),
            paper_scroll: ScrollHandle::new(),
            zoom: 100,
            status: "已就绪".into(),
            timer: None,
            queued: false,
        }
    }
    pub fn name(&self, app: &Workspace) -> String {
        if let Some(name) = &self.recovered {
            return format!("{} · {name}", app.tr("已恢复"));
        }
        self.path
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| format!("{} {}.{}", app.tr("未命名"), self.id, self.format.info().1))
    }
    pub fn invalidate(&mut self) {
        self.timer = None;
        self.queued = false;
        self.revision += 1;
        self.issues.clear();
        self.preview = None;
    }
    pub fn dirty(&self, cx: &App) -> bool {
        self.recovered.is_some() || self.editor.read(cx).value().as_str() != self.saved
    }
    pub fn confirm(&self, app: &Workspace, cx: &App) -> bool {
        !self.dirty(cx)
            || rfd::MessageDialog::new()
                .set_title("AuroraTex")
                .set_description(format!(
                    "{} — {}",
                    self.name(app),
                    app.tr("当前文档有未保存的修改。确定放弃修改吗？")
                ))
                .set_buttons(rfd::MessageButtons::YesNo)
                .show()
                == rfd::MessageDialogResult::Yes
    }
}
// Document-only commands and views are dispatched only when a tab is active.
impl std::ops::Deref for Workspace {
    type Target = Document;
    fn deref(&self) -> &Document {
        self.active.as_ref().expect("document context")
    }
}
impl std::ops::DerefMut for Workspace {
    fn deref_mut(&mut self) -> &mut Document {
        self.active.as_mut().expect("document context")
    }
}
impl Workspace {
    pub fn documents(&self) -> impl Iterator<Item = &Document> {
        self.active.iter().chain(&self.others)
    }
    pub fn activate_new(&mut self, doc: Document, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(previous) = self.active.replace(doc) {
            self.others.push(previous);
        }
        self.empty_status.clear();
        self.focus_document(w, cx);
    }
    pub fn document_at(&self, path: &Path) -> Option<usize> {
        self.documents()
            .find(|d| d.path.as_deref() == Some(path))
            .map(|d| d.id)
    }
    // Timers and build completions belong to the originating tab, including after a switch.
    pub fn for_document(&mut self, id: usize, callback: impl FnOnce(&mut Self, bool)) {
        let Some(active) = &mut self.active else {
            return;
        };
        if active.id == id {
            callback(self, true);
        } else if let Some(i) = self.others.iter().position(|d| d.id == id) {
            std::mem::swap(active, &mut self.others[i]);
            callback(self, false);
            std::mem::swap(self.active.as_mut().unwrap(), &mut self.others[i]);
        }
    }
    pub fn refresh_format(&mut self, format: Format, reset: bool, cx: &mut Context<Self>) {
        let ids = self
            .documents()
            .filter(|d| d.format == format)
            .map(|d| d.id)
            .collect::<Vec<_>>();
        for id in ids {
            self.for_document(id, |app, _| {
                if reset {
                    app.invalidate();
                    app.images.clear();
                }
                if reset || app.timer.is_some() || app.queued || app.preview.is_none() && !app.busy
                {
                    app.schedule(cx);
                }
            });
        }
    }
    pub fn focus_document(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.refresh_library(cx);
        self.rename = None;
        if !self.panels[1] && !self.panels[2] {
            self.panels[1] = true;
        }
        self.preferences = false;
        self.math_open = false;
        self.formula = None;
        self.table_picker = None;
        self.insertion = None;
        self.focus_work_area(w, cx);
        self.tab_scroll
            .scroll_to_item(self.others.iter().filter(|d| d.id < self.id).count());
        cx.notify();
    }
    pub fn cycle(&mut self, step: isize, w: &mut Window, cx: &mut Context<Self>) {
        if self.others.is_empty() {
            return;
        }
        let mut ids = self.documents().map(|d| d.id).collect::<Vec<_>>();
        ids.sort_unstable();
        let i = ids.binary_search(&self.id).unwrap();
        self.handle(
            Command::SelectDoc(ids[(i as isize + step).rem_euclid(ids.len() as isize) as usize]),
            w,
            cx,
        );
    }
    pub fn select_doc(&mut self, id: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(active) = &mut self.active else {
            return;
        };
        if active.id != id {
            let Some(other) = self.others.iter_mut().find(|d| d.id == id) else {
                return;
            };
            std::mem::swap(active, other);
        }
        self.focus_document(w, cx);
    }
    pub fn close_doc(&mut self, id: usize, w: &mut Window, cx: &mut Context<Self>) {
        if !self.documents().any(|d| d.id == id && d.confirm(self, cx)) {
            return;
        }
        if let Some(store) = &self.recovery {
            store.forget(id);
        }
        if id == self.id {
            let nearest = self
                .others
                .iter()
                .enumerate()
                .min_by_key(|(_, d)| d.id.abs_diff(id))
                .map(|(i, _)| i);
            self.active = nearest.map(|i| self.others.remove(i));
            if self.active.is_none() {
                self.show_empty_workspace(w, cx);
                return;
            }
        } else {
            self.others.retain(|d| d.id != id);
        }
        self.focus_document(w, cx);
    }
    pub fn close_all_docs(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        // Check all unsaved buffers before discarding any tabs or recovery snapshots.
        if self.confirm_exit(cx) {
            self.active = None;
            self.others.clear();
            self.show_empty_workspace(w, cx);
        }
    }
    fn show_empty_workspace(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.rename = None;
        self.nav.clear_documents();
        if let Some(layout) = self.nav.restore.take() {
            self.panels = layout;
        }
        self.detail.clear(cx);
        self.search.clear();
        self.tab = if self.project.folder.is_some() {
            Tab::Files
        } else {
            Tab::Outline
        };
        self.dismiss(w, cx);
        cx.notify();
    }
    pub fn install_draft(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let old = std::mem::replace(&mut self.settings, self.draft.clone());
        self.font_list = None;
        self.settings.apply(cx);
        #[cfg(all(target_os = "macos", not(test)))]
        if self.settings.english != old.english {
            crate::macos::menus(self.settings.english, cx);
        }
        for doc in self.active.iter_mut().chain(&mut self.others) {
            doc.linked.last_reset();
            let s = &self.settings;
            if !s.ai.enabled {
                doc.assistant.disable();
            }
            doc.editor.update(cx, |input, cx| {
                input.set_line_number(s.line_numbers, w, cx);
                if s.wrap != old.wrap {
                    input.set_soft_wrap(s.wrap, w, cx);
                }
                input.set_indent_guides(s.guides, w, cx);
                input.set_tab_width(s.spaces);
            });
        }
        self.settings_focus.focus(w);
        self.settings_notice = Some("设置已应用".into());
        if old.typst_cli != self.settings.typst_cli {
            self.refresh_format(Format::Typst, true, cx);
        }
        if old.markdown_template != self.settings.markdown_template {
            for d in self
                .active
                .iter_mut()
                .chain(&mut self.others)
                .filter(|d| d.format == Format::Markdown)
            {
                d.status = self.settings.markdown_template.name().into();
            }
        }
        if old.latex_auto != self.settings.latex_auto || old.delay != self.settings.delay {
            self.refresh_format(Format::Latex, false, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{issues, Command, Format, Root, Tab, Workspace};
    use gpui::{AppContext, TestAppContext};
    use std::fs;

    #[gpui::test]
    fn empty_start_close_and_reopen(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        cx.update(crate::bind_workspace_keys);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        let empty = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.update(|w, cx| {
                let app = view.read(cx);
                assert_eq!(app.documents().count(), 0);
                assert!(app.workspace_focus.is_focused(w));
                assert!(app.confirm_exit(cx));
            });
            assert!(cx.debug_bounds("empty-workspace").is_some());
        };
        empty(cx);
        assert!(cx.debug_bounds("document-strip").is_none());
        assert!(cx.debug_bounds("editor-body").is_none());
        assert!(cx.debug_bounds("paper-scroll").is_none());
        let key = if cfg!(target_os = "macos") {
            "cmd"
        } else {
            "ctrl"
        };
        for k in ["w", "s", "enter", "shift-i", "l", "b"] {
            cx.simulate_keystrokes(&format!("{key}-{k}"));
        }
        cx.simulate_keystrokes("ctrl-tab ctrl-shift-tab f8");
        empty(cx);
        cx.simulate_keystrokes(&format!("{key}-k"));
        cx.run_until_parked();
        cx.update(|_, cx| assert!(view.read(cx).palette.is_some()));
        cx.simulate_keystrokes("escape");
        empty(cx);
        cx.simulate_keystrokes(&format!("{key}-n"));
        cx.run_until_parked();
        let new_md = cx.debug_bounds("new-md").unwrap().center();
        cx.simulate_click(new_md, Default::default());
        cx.run_until_parked();
        cx.update(|_, cx| {
            let app = view.read(cx);
            assert_eq!(app.documents().count(), 1);
            assert_eq!(app.id, 1);
            assert!(app.editor.read(cx).value().is_empty());
        });
        cx.simulate_keystrokes(&format!("{key}-w"));
        empty(cx);
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("笔记.md");
        fs::write(&path, "# 内容").unwrap();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.handle(Command::Preferences, w, cx);
                app.install_draft(w, cx);
                app.handle(Command::Preferences, w, cx);
                app.open(path, w, cx).unwrap();
                assert_eq!(app.id, 2);
                assert_eq!(app.editor.read(cx).value().as_str(), "# 内容");
                app.handle(Command::New(Format::Markdown), w, cx);
                app.handle(Command::CloseDoc(2), w, cx);
                assert_eq!(app.id, 3);
                app.handle(Command::CloseDoc(3), w, cx);
                app.for_document(3, |_, _| panic!("callback for a closed tab"));
            })
        });
        empty(cx);
        let start = cx.debug_bounds("start-new").unwrap().center();
        cx.simulate_click(start, Default::default());
        cx.run_until_parked();
        let new_md = cx.debug_bounds("new-md").unwrap().center();
        cx.simulate_click(new_md, Default::default());
        cx.run_until_parked();
        let close = cx.debug_bounds("close-doc-4").unwrap().center();
        cx.simulate_click(close, Default::default());
        empty(cx);
    }

    #[gpui::test]
    fn close_all_while_compiling_keeps_project_available(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("note.md"), "# Project").unwrap();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.settings.typst_cli = None;
                app.project = crate::project::Project::scan(dir.path().to_owned()).unwrap();
                app.handle(Command::File(0), w, cx);
                app.load(None, Format::Typst, "#missing()".into(), w, cx);
                assert!(app.busy);
                app.handle(Command::FocusMode, w, cx);
                app.handle(Command::CloseAllDocs, w, cx);
            })
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("sidebar-strip").is_some());
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                assert!(app.active.is_none() && app.others.is_empty());
                assert!(app.tab == Tab::Files);
                assert!(app.nav.restore.is_none());
                app.handle(Command::File(0), w, cx);
                assert_eq!(app.documents().count(), 1);
                assert_eq!(app.editor.read(cx).value().as_str(), "# Project");
                assert!(!app.can_navigate(false));
            })
        });
    }

    #[gpui::test]
    fn editor_keys(cx: &mut TestAppContext) {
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
                app.settings.spaces = 2;
                app.settings.latex_auto = false;
                app.load(None, Format::Latex, String::new(), w, cx);
            })
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("tab");
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                assert_eq!(app.editor.read(cx).value().as_str(), "  ");
                app.handle(Command::Preferences, w, cx);
                app.handle(Command::Spaces(2), w, cx);
                app.install_draft(w, cx);
                assert!(app.preferences);
                assert!(app.settings_focus.is_focused(w));
                app.handle(Command::Preferences, w, cx);
            })
        });
        cx.simulate_keystrokes("tab");
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                assert_eq!(app.editor.read(cx).value().as_str(), "      ");
                app.handle(Command::Find, w, cx);
            })
        });
        cx.run_until_parked();
        cx.simulate_input("query");
        cx.update(|_, cx| assert_eq!(view.read(cx).editor.read(cx).value().as_str(), "      "));
    }
    #[gpui::test]
    fn switching_tabs(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("笔记.md");
        fs::write(&path, "# 你好\n\n## 世界").unwrap();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.settings.latex_auto = false;
                app.settings.typst_cli = None;
                app.open(path.clone(), w, cx).unwrap();
                app.handle(Command::Zoom(20), w, cx);
                app.handle(Command::Jump(2), w, cx);
                app.load(None, Format::Latex, "first".into(), w, cx);
                app.handle(Command::Insert(0), w, cx);
                app.load(None, Format::Latex, "second".into(), w, cx);
                app.load(None, Format::Typst, "#missing()".into(), w, cx);
                app.select_doc(3, w, cx);
                assert_eq!(app.documents().count(), 4);
                assert_eq!(app.build_state().1, "待编译");
            })
        });
        cx.run_until_parked();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                assert_eq!(app.editor.read(cx).value().as_str(), "second");
                assert!(app.preview.is_none() && app.issues.is_empty());
                assert!(app.tab == Tab::Outline);
                app.select_doc(4, w, cx);
                assert_eq!(app.build_state().1, "编译失败");
                app.close_doc(4, w, cx);
                app.select_doc(2, w, cx);
                assert!(app.dirty(cx));
                app.open(path.clone(), w, cx).unwrap();
                assert_eq!(app.documents().count(), 3);
                assert_eq!(app.zoom, 120);
                assert_eq!(app.editor.read(cx).cursor_position().line, 2);
                assert_eq!(app.build_state().1, "实时排版");
                assert!(app.preview.is_none() && app.images.is_empty());
                assert_eq!(app.flow.anchors().len(), 2);
                app.issues
                    .push(issues::Issue::warning(None, None, "Reference".into()));
                assert_eq!(app.build_state().1, "编译警告");
                app.settings.english = true;
                assert_eq!(app.tr(app.build_state().1), "Build warning");
                app.settings.spaces = 2;
                app.handle(Command::Preferences, w, cx);
                for cmd in [
                    Command::Lines,
                    Command::Guides,
                    Command::Wrap,
                    Command::Wrap,
                    Command::Spaces(2),
                ] {
                    app.handle(cmd, w, cx);
                }
                assert_eq!(app.settings.spaces, 2);
                app.install_draft(w, cx);
                assert!(app.preferences);
                assert!(app.settings_focus.is_focused(w));
                app.handle(Command::Preferences, w, cx);
                assert_eq!(app.settings.spaces, 4);
                assert_eq!(app.editor.read(cx).value().as_str(), "# 你好\n\n## 世界");
                app.handle(Command::Rename, w, cx);
                app.rename
                    .as_ref()
                    .unwrap()
                    .0
                    .update(cx, |e, cx| e.set_value("新文件.md", w, cx));
                app.handle(Command::CommitName, w, cx);
                assert!(folder.path().join("新文件.md").exists(), "{}", app.status);
            })
        });
    }
}

#[cfg(test)]
mod integration {
    use crate::{Command, Root, Workspace};
    use gpui::{AppContext, TestAppContext};
    #[gpui::test]
    #[ignore = "requires TeX and Poppler"]
    fn three_previews(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        let dir = tempfile::tempdir().unwrap();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.settings.latex_auto = false;
                for (name, body) in [
                    ("a.tex", r"first\newpage second"),
                    ("b.tex", r"see \ref{missing}"),
                    ("c.md", "# Note"),
                ] {
                    let path = dir.path().join(name);
                    let text = if name.ends_with(".tex") {
                        format!(
                            r"\documentclass{{article}}\begin{{document}}{body}\end{{document}}"
                        )
                    } else {
                        body.into()
                    };
                    std::fs::write(&path, text).unwrap();
                    app.open(path, w, cx).unwrap();
                    if name.ends_with(".tex") {
                        app.handle(Command::Build, w, cx);
                    }
                }
            })
        });
        cx.run_until_parked();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                assert_eq!(app.id, 3);
                assert_eq!(app.build_state().1, "实时排版");
                assert!(app.preview.is_none());
                app.select_doc(1, w, cx);
                assert_eq!(app.images.len(), 2);
                app.handle(Command::Page(1), w, cx);
                let second = app.images[app.page].0.clone();
                app.select_doc(2, w, cx);
                assert_eq!(app.build_state().1, "编译警告");
                assert_eq!(app.page, 0);
                assert!(app.preview.as_ref().unwrap().pdf.starts_with(b"%PDF"));
                app.select_doc(1, w, cx);
                assert_eq!(app.page, 1);
                assert!(std::sync::Arc::ptr_eq(&second, &app.images[app.page].0));
                app.select_doc(3, w, cx);
                assert!(app.preview.is_none() && app.images.is_empty());
                assert_eq!(app.flow.anchors().len(), 1);
            })
        });
    }
}
