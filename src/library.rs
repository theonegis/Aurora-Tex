pub mod doi;
use super::*;
use crate::{
    header::glyph,
    view::{column, row, spacer},
};
use biblatex::{Bibliography, ChunksExt};
use gpui::prelude::FluentBuilder;
use std::collections::BTreeSet;

pub struct Entry {
    pub key: String,
    pub title: String,
    author: String,
    file: String,
}
#[derive(Default)]
pub struct Index {
    pub entries: Vec<Entry>,
    pub labels: Vec<(PathBuf, String)>,
    problems: Vec<String>,
}
pub struct Library {
    pub index: Index,
    extra: Vec<PathBuf>,
    filter: Entity<InputState>,
    task: Option<Task<()>>,
}
impl Library {
    pub fn new(w: &mut Window, cx: &mut Context<Workspace>) -> Self {
        let filter = cx.new(|cx| InputState::new(w, cx).validate(|s, _| !s.contains(['\r', '\n'])));
        cx.subscribe(&filter, |_, _, _: &InputEvent, cx| cx.notify())
            .detach();
        Self {
            filter,
            index: Index::default(),
            extra: vec![],
            task: None,
        }
    }
}

fn scan(mut paths: BTreeSet<PathBuf>, near: Option<PathBuf>, sources: Vec<PathBuf>) -> Index {
    let mut index = Index::default();
    if let Some(dir) = near {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = entry.path();
            if p.extension().is_some_and(|v| v.eq_ignore_ascii_case("bib"))
                && entry.file_type().is_ok_and(|t| t.is_file())
            {
                paths.insert(p);
            }
        }
    }
    for path in sources {
        if let Ok(text) = fs::read_to_string(&path) {
            let Some(format) = Format::detect(&path) else {
                continue;
            };
            for key in crate::completion::labels(format, &text) {
                index.labels.push((path.clone(), key));
            }
        }
    }
    for path in paths {
        let file = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let db = match fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| Bibliography::parse(&text).map_err(|e| e.to_string()))
        {
            Ok(db) => db,
            Err(e) => {
                index.problems.push(format!("{file} · {e}"));
                continue;
            }
        };
        for entry in db.iter() {
            let field = |name: &str| {
                entry
                    .get(name)
                    .map(|c| c.format_verbatim())
                    .unwrap_or_default()
            };
            let author = [field("author"), field("year")]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
            index.entries.push(Entry {
                key: entry.key.clone(),
                title: field("title"),
                author,
                file: file.clone(),
            });
        }
    }
    index.entries.sort_by(|a, b| a.key.cmp(&b.key));
    index
}

impl Workspace {
    pub fn refresh_library(&mut self, cx: &mut Context<Self>) {
        self.library.index = Index::default();
        let mut paths = self
            .project
            .bibs
            .iter()
            .chain(&self.library.extra)
            .cloned()
            .collect::<BTreeSet<_>>();
        let current = self.active.as_ref().and_then(|doc| doc.path.as_deref());
        let near = current.and_then(Path::parent).map(Path::to_owned);
        let mut sources = self.project.files.clone();
        if let Some(p) = self.project.target(current) {
            if let Some(dir) = p.parent() {
                // Also follow local references in a nested library when no project is open.
                let text = self
                    .document_at(p)
                    .and_then(|id| self.documents().find(|d| d.id == id))
                    .map(|d| d.editor.read(cx).value().to_string())
                    .unwrap_or_default();
                for name in bibliography_names(self.format, &text) {
                    let mut path = dir.join(name);
                    if !path
                        .extension()
                        .is_some_and(|v| v.eq_ignore_ascii_case("bib"))
                    {
                        path = dir.join(format!("{name}.bib"));
                    }
                    if let Ok(p) = path.canonicalize() {
                        if p.starts_with(dir) {
                            paths.insert(p);
                        }
                    }
                }
            }
        }
        sources.retain(|p| Format::detect(p) != Some(Format::Markdown));
        let task = cx
            .background_executor()
            .spawn(async move { scan(paths, near, sources) });
        self.library.task = Some(cx.spawn(async move |app, cx| {
            let index = task.await;
            let _ = app.update(cx, |app, cx| {
                app.library.index = index;
                cx.notify()
            });
        }));
    }
    pub fn import_bib(&mut self, cx: &mut Context<Self>) {
        if let Some(paths) = rfd::FileDialog::new()
            .add_filter("BibTeX / BibLaTeX", &["bib"])
            .pick_files()
        {
            self.library.extra.extend(paths);
            self.library.extra.sort();
            self.library.extra.dedup();
            self.refresh_library(cx);
        }
    }
    pub fn cite(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(entry) = self.library.index.entries.get(index) else {
            return;
        };
        let key = &entry.key;
        let text = match self.format {
            Format::Latex => format!("\\cite{{{key}}}"),
            Format::Typst => format!("@{key}"),
            Format::Markdown => format!("[@{key}]"),
        };
        self.panels[1] = true;
        self.editor.update(cx, |e, cx| {
            e.replace(text, w, cx);
            e.focus(w, cx);
        });
    }
    pub fn library_panel(&self, cx: &Context<Self>) -> Div {
        let library = &self.library;
        let mut results = column()
            .id("citations")
            .overflow_y_scroll()
            .flex_1()
            .gap_1();
        let hover = self.hover_fill();
        let query = library.filter.read(cx).value().to_lowercase();
        let mut count = 0;
        for (index, e) in library.index.entries.iter().enumerate() {
            if ![&e.key, &e.author, &e.title, &e.file]
                .iter()
                .any(|s| s.to_lowercase().contains(&query))
            {
                continue;
            }
            count += 1;
            if count > 100 {
                continue;
            }
            results = results.child(
                column()
                    .id(("cite", index))
                    .p_2()
                    .gap_1()
                    .flex_shrink_0()
                    .bg(self.surface())
                    .border_1()
                    .border_color(self.line())
                    .rounded(px(8.))
                    .cursor_pointer()
                    .hover(move |v| v.bg(hover))
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(e.title.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(self.muted_ink())
                            .truncate()
                            .child(e.author.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(self.settings.header_accent())
                            .truncate()
                            .child(format!("{} · {}", e.key, e.file)),
                    )
                    .on_click(
                        cx.listener(move |app, _, w, cx| app.handle(Command::Cite(index), w, cx)),
                    ),
            );
        }
        column()
            .p_2()
            .gap_2()
            .flex_1()
            .text_size(px(13.))
            .child(
                row()
                    .child(
                        self.button("add-bib", "导入 .bib", Command::ImportBib, false, cx)
                            .text_xs(),
                    )
                    .when(self.active.is_some(), |v| {
                        v.child(
                            self.button("doi", "DOI", Command::InsertDoi, false, cx)
                                .text_xs(),
                        )
                    })
                    .child(spacer())
                    .child(self.icon("tabler/refresh", "刷新", Command::Reindex, cx)),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(self.muted_ink())
                    .child(self.tr("搜索题名、作者或引用键，点击插入引用。")),
            )
            .child(Input::new(&library.filter))
            .children(
                library
                    .index
                    .problems
                    .iter()
                    .map(|s| div().text_xs().text_color(rgb(0xcd8122)).child(s.clone())),
            )
            .child(
                row()
                    .child(glyph("tabler/book", 15., self.muted_ink()))
                    .child(format!("{} · {count}", self.tr("文献"))),
            )
            .when(count > 100, |v| {
                v.child(self.tr("仅显示前 100 条，请缩小搜索范围。"))
            })
            .child(results)
    }
}

fn bibliography_names(format: Format, source: &str) -> impl Iterator<Item = &str> {
    static LATEX: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"\\(?:addbibresource|bibliography)\s*(?:\[[^\]]*\]\s*)?\{([^{}]+)\}")
            .unwrap()
    });
    static TYPST: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r#"#bibliography\s*\(\s*"([^"]+)""#).unwrap()
    });
    let pattern = if format == Format::Typst {
        &TYPST
    } else {
        &LATEX
    };
    pattern.captures_iter(source).flat_map(move |c| {
        c.get(1)
            .unwrap()
            .as_str()
            .splitn(
                if format == Format::Typst {
                    1
                } else {
                    usize::MAX
                },
                ',',
            )
            .map(str::trim)
    })
}
