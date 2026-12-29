//! Project-wide literal search. Stage replacements in undoable buffers until reviewed.
use super::*;
use crate::view::{column, row, spacer};
use anyhow::{ensure, Result};
use gpui::prelude::FluentBuilder;
use std::{collections::HashMap, ops::Range};

pub struct ProjectSearch {
    pub query: Entity<InputState>,
    replacement: Entity<InputState>,
    job: Option<Task<()>>,
    results: Option<Results>,
}
struct FileMatches {
    path: PathBuf,
    text: String,
    hits: Vec<(Range<usize>, usize)>,
}
struct Results {
    query: String,
    files: Vec<FileMatches>,
    skipped: usize,
}
fn scan(files: Vec<PathBuf>, mut open: HashMap<PathBuf, String>, query: String) -> Results {
    let mut results = Results {
        query,
        files: vec![],
        skipped: 0,
    };
    if results.query.is_empty() {
        return results;
    }
    for path in files {
        let Some(text) = open
            .remove(&path)
            .or_else(|| fs::read_to_string(&path).ok())
        else {
            results.skipped += 1;
            continue;
        };
        let (mut line, mut last) = (1, 0);
        let hits = text
            .match_indices(&results.query)
            .map(|(start, s)| {
                line += text[last..start].bytes().filter(|&b| b == b'\n').count();
                last = start;
                (start..start + s.len(), line)
            })
            .collect::<Vec<_>>();
        if !hits.is_empty() {
            results.files.push(FileMatches { path, text, hits });
        }
    }
    results
}
impl ProjectSearch {
    pub fn new(w: &mut Window, cx: &mut Context<Workspace>) -> Self {
        let query = cx.new(|cx| InputState::new(w, cx).validate(|s, _| !s.contains(['\r', '\n'])));
        let replacement =
            cx.new(|cx| InputState::new(w, cx).validate(|s, _| !s.contains(['\r', '\n'])));
        cx.subscribe_in(&query, w, |app, _, event: &InputEvent, w, cx| match event {
            InputEvent::Change => {
                app.search.clear();
                cx.notify();
            }
            InputEvent::PressEnter { .. } => app.handle(Command::SearchProject, w, cx),
            _ => {}
        })
        .detach();
        Self {
            query,
            replacement,
            job: None,
            results: None,
        }
    }
    pub fn clear(&mut self) {
        self.job = None;
        self.results = None;
    }
}
impl Workspace {
    pub fn search_project(&mut self, cx: &mut Context<Self>) {
        self.search.clear();
        let query = self.search.query.read(cx).value().to_string();
        if query.is_empty() {
            return;
        }
        let open = self
            .documents()
            .filter_map(|doc| Some((doc.path.clone()?, doc.editor.read(cx).value().to_string())))
            .collect::<HashMap<_, _>>();
        let files = if self.project.folder.is_some() {
            self.project.files.clone()
        } else {
            let mut paths = open.keys().cloned().collect::<Vec<_>>();
            paths.sort();
            paths
        };
        let task = cx
            .background_executor()
            .spawn(async move { scan(files, open, query) });
        self.search.job = Some(cx.spawn(async move |app, cx| {
            let results = task.await;
            let _ = app.update(cx, |app, cx| {
                app.search.results = Some(results);
                cx.notify()
            });
        }));
    }
    fn check_file(&self, file: &FileMatches, cx: &App) -> Result<()> {
        let error = self.tr("内容已变化，请重新搜索");
        ensure!(
            file.path.canonicalize()? == file.path && file.path.is_file(),
            "{error}"
        );
        if let Some(doc) = self
            .documents()
            .find(|d| d.path.as_ref() == Some(&file.path))
        {
            ensure!(
                !doc.editor.read(cx).is_composing()
                    && doc.editor.read(cx).value().as_str() == file.text
                    && fs::read_to_string(&file.path)? == doc.saved,
                "{error}"
            );
        } else {
            ensure!(fs::read_to_string(&file.path)? == file.text, "{error}");
        }
        Ok(())
    }
    pub fn visit_match(
        &mut self,
        i: usize,
        j: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        let Some(file) = self.search.results.as_ref().and_then(|r| r.files.get(i)) else {
            return Ok(());
        };
        let Some((range, _)) = file.hits.get(j).cloned() else {
            return Ok(());
        };
        self.check_file(file, cx)?;
        self.panels[1] = true;
        if let Some(id) = self.document_at(&file.path) {
            self.select_doc(id, w, cx);
        } else {
            self.load(
                Some(file.path.clone()),
                Format::detect(&file.path).unwrap(),
                file.text.clone(),
                w,
                cx,
            );
        }
        self.editor.update(cx, |e, cx| e.select_bytes(range, w, cx));
        Ok(())
    }
    pub fn replace_project(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        let Some(results) = self.search.results.as_ref() else {
            return Ok(());
        };
        let replacement = self.search.replacement.read(cx).value();
        if results.query != self.search.query.read(cx).value().as_str()
            || results.query == replacement.as_str()
        {
            return Ok(());
        }
        for file in &results.files {
            self.check_file(file, cx)?;
        }
        self.search.job = None;
        let results = self.search.results.take().unwrap();
        if results.files.is_empty() {
            return Ok(());
        }
        for file in results.files {
            let updated = file.text.replace(&results.query, &replacement);
            let id = if let Some(id) = self.document_at(&file.path) {
                id
            } else {
                let id = self.next_id;
                self.next_id += 1;
                let format = Format::detect(&file.path).unwrap();
                let doc = Document::new(
                    id,
                    Some(file.path),
                    format,
                    file.text,
                    w,
                    &self.settings,
                    cx,
                );
                if self.active.is_none() {
                    self.activate_new(doc, w, cx);
                } else {
                    self.others.push(doc);
                }
                id
            };
            self.for_document(id, |app, _| {
                app.review = true;
                app.editor
                    .update(cx, |e, cx| e.replace_document(&updated, w, cx));
            });
        }
        self.status = self.tr("替换已暂存，请逐个标签检查后保存").into();
        Ok(())
    }
    pub fn search_panel(&self, cx: &Context<Self>) -> Div {
        let s = &self.search;
        let hover = self.hover_fill();
        let mut panel = column()
            .flex_1()
            .min_h_0()
            .gap_2()
            .p_2()
            .text_size(px(13.))
            .child(
                row()
                    .child(self.tr("项目搜索"))
                    .child(spacer())
                    .child(self.icon("tabler/folder-open", "打开文件夹", Command::Folder, cx)),
            )
            .child(
                div()
                    .truncate()
                    .text_xs()
                    .text_color(self.muted_ink())
                    .child(
                        self.project
                            .folder
                            .as_ref()
                            .map(|p| p.display().to_string())
                            .unwrap_or_else(|| self.tr("已打开的文件").into()),
                    ),
            )
            .child(
                column()
                    .gap_1()
                    .child(self.tr("查找内容"))
                    .child(Input::new(&s.query)),
            )
            .child(
                column()
                    .gap_1()
                    .child(self.tr("替换为"))
                    .child(Input::new(&s.replacement)),
            )
            .child(
                row()
                    .child(self.button("scan-project", "搜索", Command::SearchProject, true, cx))
                    .child(spacer())
                    .when(
                        s.results.as_ref().is_some_and(|r| !r.files.is_empty()),
                        |v| {
                            v.child(self.button(
                                "replace-project",
                                "全部替换",
                                Command::ReplaceAll,
                                false,
                                cx,
                            ))
                        },
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(self.muted_ink())
                    .child(self.tr("替换后请检查各标签并手动保存。")),
            );
        let Some(results) = &s.results else {
            return panel.when(s.job.is_some(), |v| v.child(self.tr("搜索中…")));
        };
        let count = results.files.iter().map(|f| f.hits.len()).sum::<usize>();
        panel = panel.child(format!(
            "{count} {} · {} {}",
            self.tr("处匹配"),
            results.files.len(),
            self.tr("份文件")
        ));
        if results.skipped > 0 {
            panel = panel.child(format!("{} {}", results.skipped, self.tr("份文件无法读取")));
        }
        let mut list = column()
            .id("project-results")
            .overflow_y_scroll()
            .flex_1()
            .min_h_0();
        let mut shown = 0;
        for (i, file) in results.files.iter().enumerate() {
            if shown >= 300 {
                break;
            }
            let name = file
                .path
                .strip_prefix(self.project.folder.as_deref().unwrap_or(Path::new("")))
                .unwrap_or(&file.path);
            list = list.child(
                div()
                    .mt_2()
                    .flex_shrink_0()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(name.display().to_string()),
            );
            for (j, (range, n)) in file.hits.iter().enumerate().take(300 - shown) {
                shown += 1;
                let start = file.text[..range.start]
                    .rsplit('\n')
                    .next()
                    .unwrap()
                    .chars()
                    .rev()
                    .take(8)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect::<String>();
                let snippet = file.text[range.start..]
                    .chars()
                    .take_while(|&c| c != '\n')
                    .take(60)
                    .collect::<String>();
                list = list.child(
                    row()
                        .id(("hit", shown))
                        .flex_shrink_0()
                        .rounded(px(6.))
                        .p_1()
                        .gap_2()
                        .cursor_pointer()
                        .hover(move |v| v.bg(hover))
                        .child(
                            div()
                                .text_xs()
                                .text_color(self.settings.header_accent())
                                .child(n.to_string()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .child(format!("{start}{snippet}")),
                        )
                        .on_click(cx.listener(move |app, _, w, cx| {
                            app.handle(Command::Match(i, j), w, cx)
                        })),
                );
            }
        }
        panel
            .when(shown < count, |v| {
                v.child(self.tr("仅列出前 300 处，全部替换作用于所有匹配。"))
            })
            .child(list)
    }
}

#[cfg(test)]
mod tests {
    use crate::{project::Project, Root, Workspace};
    use gpui::{AppContext, TestAppContext};
    use std::fs;

    #[gpui::test]
    fn replace_without_open_tabs(cx: &mut TestAppContext) {
        use crate::{Command, Tab};
        cx.update(gpui_component::init);
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("one.md"), "before").unwrap();
        fs::write(dir.path().join("two.md"), "before").unwrap();
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.project = Project::scan(dir.path().to_owned()).unwrap();
                app.handle(Command::Tab(Tab::Search), w, cx);
                app.search
                    .query
                    .update(cx, |e, cx| e.set_value("before", w, cx));
                app.search
                    .replacement
                    .update(cx, |e, cx| e.set_value("after", w, cx));
            })
        });
        cx.run_until_parked();
        cx.update(|w, cx| view.update(cx, |app, cx| app.handle(Command::SearchProject, w, cx)));
        cx.run_until_parked();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                assert_eq!(app.documents().count(), 0);
                app.handle(Command::ReplaceAll, w, cx);
                assert_eq!(app.documents().count(), 2);
                for doc in app.documents() {
                    assert!(doc.review && doc.dirty(cx));
                    assert_eq!(doc.editor.read(cx).value().as_str(), "after");
                    assert_eq!(
                        fs::read_to_string(doc.path.as_ref().unwrap()).unwrap(),
                        "before"
                    );
                }
            })
        });
    }

    #[gpui::test]
    fn staged_project_edits(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let first = root.join("a.tex");
        let second = root.join("b.tex");
        fs::write(&first, "disk").unwrap();
        fs::write(&second, "湖泊\n湖泊").unwrap();
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.settings.latex_auto = false;
                app.project = Project::scan(root).unwrap();
                app.open(first.clone(), w, cx).unwrap();
                app.editor
                    .update(cx, |e, cx| e.replace_document("研究湖泊", w, cx));
                app.search
                    .query
                    .update(cx, |e, cx| e.set_value("湖泊", w, cx));
                app.search
                    .replacement
                    .update(cx, |e, cx| e.set_value("水库", w, cx));
            })
        });
        cx.run_until_parked();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.handle(crate::Command::Tab(crate::Tab::Search), w, cx);
            })
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                let files = &app.search.results.as_ref().unwrap().files;
                assert_eq!(files.len(), 2);
                assert_eq!(files[1].hits[1].1, 2);
                app.visit_match(0, 0, w, cx).unwrap();
                assert_eq!(app.editor.read(cx).cursor(), "研究湖泊".len());
                fs::write(&second, "external").unwrap();
                assert!(app.replace_project(w, cx).is_err());
                assert_eq!(app.editor.read(cx).value().as_str(), "研究湖泊");
                fs::write(&second, "湖泊\n湖泊").unwrap();
                app.replace_project(w, cx).unwrap();
            })
        });
        cx.run_until_parked();
        cx.update(|_, cx| {
            view.update(cx, |app, cx| {
                assert_eq!(app.editor.read(cx).value().as_str(), "研究水库");
                assert_eq!(app.others[0].editor.read(cx).value().as_str(), "水库\n水库");
                assert!(app
                    .documents()
                    .all(|d| d.review && d.dirty(cx) && d.revision > 0));
                assert_eq!(fs::read_to_string(&first).unwrap(), "disk");
                assert_eq!(fs::read_to_string(&second).unwrap(), "湖泊\n湖泊");
            })
        });
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-z"
        } else {
            "ctrl-z"
        });
        cx.update(|_, cx| assert_eq!(view.read(cx).editor.read(cx).value().as_str(), "研究湖泊"));
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-shift-z"
        } else {
            "ctrl-y"
        });
        cx.update(|_, cx| {
            view.update(cx, |app, cx| {
                app.save(false, None, cx).unwrap();
                assert_eq!(fs::read_to_string(&first).unwrap(), "研究水库");
                assert!(!app.review);
            })
        });
    }
}
