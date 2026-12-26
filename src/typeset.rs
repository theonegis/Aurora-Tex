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

pub fn typeset(text: String, root: &Path) -> anyhow::Result<PagedDocument> {
    let id = FileId::new(None, VirtualPath::new("/__aurora_editor__.typ"));
    let guard = COMPILER
        .lock()
        .map_err(|_| anyhow::anyhow!("排版引擎异常"))?;
    let (engine, inputs) = &*guard;
    *inputs.0.write().unwrap() = Some(Snapshot {
        main: Source::new(id, text),
        files: FileSystemResolver::new(root.into()),
    });
    let result = engine.compile(id).output;
    *inputs.0.write().unwrap() = None;
    result.map_err(|e| anyhow::anyhow!("{e}"))
}
