//! Share Typst's lazily loaded fonts across edits. Each compile gets fresh file contents.
use std::{path::Path, sync::LazyLock};
use typst::{
    diag::{FileError, FileResult, SourceDiagnostic},
    foundations::{Bytes, Datetime, Duration},
    syntax::{DiagSpan, DiagSpanKind, FileId, RootedPath, Source, VirtualPath, VirtualRoot},
    text::{Font, FontBook},
    utils::LazyHash,
    Library, LibraryExt, World,
};
use typst_kit::{
    datetime::Time,
    files::{FileLoader, FileStore, FsRoot},
    fonts::{self, FontStore},
};
use typst_layout::PagedDocument;

static LIBRARY: LazyLock<LazyHash<Library>> = LazyLock::new(|| LazyHash::new(Library::default()));
static FONTS: LazyLock<FontStore> = LazyLock::new(|| {
    let mut store = FontStore::new();
    store.extend(fonts::embedded());
    store.extend(fonts::system());
    store
});

struct Project(FsRoot);
impl FileLoader for Project {
    fn load(&self, id: FileId) -> FileResult<Bytes> {
        if id.root() != &VirtualRoot::Project {
            return Err(FileError::AccessDenied);
        }
        self.0.load(id.vpath())
    }
}

struct Snapshot {
    main: Source,
    files: FileStore<Project>,
    time: Time,
}
impl World for Snapshot {
    fn library(&self) -> &LazyHash<Library> {
        &LIBRARY
    }
    fn book(&self) -> &LazyHash<FontBook> {
        FONTS.book()
    }
    fn font(&self, index: usize) -> Option<Font> {
        FONTS.font(index)
    }
    fn today(&self, offset: Option<Duration>) -> Option<Datetime> {
        self.time.today(offset)
    }
    fn main(&self) -> FileId {
        self.main.id()
    }
    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main() {
            Ok(self.main.clone())
        } else {
            self.files.source(id)
        }
    }
    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if id == self.main() {
            Ok(Bytes::from_string(self.main.text().to_owned()))
        } else {
            self.files.file(id)
        }
    }
}

pub fn source_range(source: &Source, span: impl Into<DiagSpan>) -> Option<std::ops::Range<usize>> {
    let span = span.into();
    if span.id() != Some(source.id()) {
        return None;
    }
    match span.get() {
        DiagSpanKind::Detached => None,
        DiagSpanKind::Number { num, sub_range, .. } => source.range(num, sub_range),
        DiagSpanKind::Range { range, .. } => Some(range),
    }
}

pub fn typeset(
    text: String,
    root: &Path,
) -> anyhow::Result<(PagedDocument, Vec<crate::issues::Issue>, Source)> {
    let id = RootedPath::new(
        VirtualRoot::Project,
        VirtualPath::new("/__aurora_editor__.typ")?,
    )
    .intern();
    let world = Snapshot {
        main: Source::new(id, text),
        files: FileStore::new(Project(FsRoot::new(root.into()))),
        time: Time::system(),
    };
    let compiled = typst::compile::<PagedDocument>(&world);
    typst::comemo::evict(10);
    let issue = |item: &SourceDiagnostic| {
        let file = item.span.id();
        let path = file
            .filter(|f| *f != id && f.root() == &VirtualRoot::Project)
            .and_then(|f| f.vpath().realize(root).ok());
        let line = file.and_then(|f| {
            let src = world.source(f).ok()?;
            src.lines()
                .byte_to_line(source_range(&src, item.span)?.start)
        });
        let mut issue = if item.severity == typst::diag::Severity::Warning {
            crate::issues::Issue::warning(path, line, item.message.to_string())
        } else {
            crate::issues::Issue::new(path, line, item.message.to_string())
        };
        if let Some(hint) = item.hints.first() {
            issue.detail.push(' ');
            issue.detail.push_str(&hint.v);
        }
        issue
    };
    let warnings = compiled.warnings.iter().map(issue).collect();
    let doc = compiled
        .output
        .map_err(|errors| crate::issues::Issues(errors.iter().take(20).map(issue).collect()))?;
    Ok((doc, warnings, world.main))
}
