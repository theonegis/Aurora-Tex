//! Reuse the font book and lazy font slots across previews. Each compile gets
//! a new input snapshot and a fresh resolver for files relative to that input.
use std::{
    borrow::Cow,
    path::Path,
    sync::{Arc, LazyLock, Mutex, RwLock},
};
use typst::{
    diag::FileResult,
    foundations::Bytes,
    layout::PagedDocument,
    syntax::{FileId, Source, VirtualPath},
};
use typst_as_lib::{
    file_resolver::{FileResolver, FileSystemResolver},
    typst_kit_options::TypstKitFontOptions,
    TypstEngine,
};

struct Snapshot {
    main: Source,
    files: FileSystemResolver,
}
#[derive(Clone, Default)]
struct Inputs(Arc<RwLock<Option<Snapshot>>>);
impl FileResolver for Inputs {
    fn resolve_source(&self, id: FileId) -> FileResult<Cow<'_, Source>> {
        let guard = self.0.read().unwrap();
        let input = guard.as_ref().expect("active typesetting job");
        if id == input.main.id() {
            return Ok(Cow::Owned(input.main.clone()));
        }
        Ok(Cow::Owned(input.files.resolve_source(id)?.into_owned()))
    }
    fn resolve_binary(&self, id: FileId) -> FileResult<Cow<'_, Bytes>> {
        let guard = self.0.read().unwrap();
        let input = guard.as_ref().expect("active typesetting job");
        Ok(Cow::Owned(input.files.resolve_binary(id)?.into_owned()))
    }
}

static COMPILER: LazyLock<Mutex<(TypstEngine, Inputs)>> = LazyLock::new(|| {
    let inputs = Inputs::default();
    let engine = TypstEngine::builder()
        .add_file_resolver(inputs.clone())
        .search_fonts_with(
            TypstKitFontOptions::default()
                .include_system_fonts(true)
                .include_embedded_fonts(true),
        )
        .build();
    Mutex::new((engine, inputs))
});

pub fn typeset(
    text: String,
    root: &Path,
) -> anyhow::Result<(PagedDocument, Vec<crate::issues::Issue>, Source)> {
    let id = FileId::new(None, VirtualPath::new("/__aurora_editor__.typ"));
    let guard = COMPILER
        .lock()
        .map_err(|_| anyhow::anyhow!("排版引擎异常"))?;
    let (engine, inputs) = &*guard;
    let main = Source::new(id, text);
    *inputs.0.write().unwrap() = Some(Snapshot {
        main: main.clone(),
        files: FileSystemResolver::new(root.into()),
    });
    let compiled = engine.compile(id);
    let warnings = compiled
        .warnings
        .iter()
        .map(|item| {
            let file = item.span.id();
            let path = file
                .filter(|f| *f != id)
                .and_then(|f| f.vpath().resolve(root));
            let line = file.and_then(|f| {
                let src = inputs.resolve_source(f).ok()?;
                let pos = src.range(item.span)?.start;
                Some(src.text()[..pos].matches('\n').count())
            });
            crate::issues::Issue::warning(path, line, item.message.to_string())
        })
        .collect();
    let result = compiled.output;
    let result = result.map_err(|err| {
        if let typst_as_lib::TypstAsLibError::TypstSource(errors) = &err {
            let mut issues = vec![];
            for error in errors.iter().take(20) {
                let file = error.span.id();
                let path = file
                    .filter(|f| *f != id)
                    .and_then(|f| f.vpath().resolve(root));
                let line = file.and_then(|f| {
                    let source = inputs.resolve_source(f).ok()?;
                    let range = source.range(error.span)?;
                    Some(
                        source.text()[..range.start]
                            .bytes()
                            .filter(|b| *b == b'\n')
                            .count(),
                    )
                });
                let mut item = crate::issues::Issue::new(path, line, error.message.to_string());
                if let Some(hint) = error.hints.first() {
                    item.detail.push(' ');
                    item.detail.push_str(hint);
                }
                issues.push(item);
            }
            if !issues.is_empty() {
                return anyhow::Error::new(crate::issues::Issues(issues));
            }
        }
        anyhow::anyhow!("{err}")
    });
    *inputs.0.write().unwrap() = None;
    result.map(|doc| (doc, warnings, main))
}
