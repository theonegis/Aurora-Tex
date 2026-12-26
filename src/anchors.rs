//! Source rows and normalized page coordinates survive zoom and window resizing.
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use typst::{
    layout::{Frame, FrameItem, PagedDocument},
    syntax::Source,
};

#[derive(Debug, Clone)]
pub struct Anchor {
    pub line: usize,
    pub page: usize,
    pub column: usize,
    pub x: f32,
    pub y: f32,
    pub file: Option<PathBuf>,
}

pub fn layout(doc: &PagedDocument, source: &Source, markdown: &[(usize, usize)]) -> Vec<Anchor> {
    fn walk(
        frame: &Frame,
        left: f64,
        top: f64,
        visit: &mut impl FnMut(typst::syntax::Span, usize, f64, f64),
    ) {
        for (pos, item) in frame.items() {
            let mut x = left + pos.x.to_pt();
            let y = top + pos.y.to_pt();
            match item {
                FrameItem::Group(g) => walk(
                    &g.frame,
                    x + g.transform.tx.to_pt(),
                    y + g.transform.ty.to_pt(),
                    visit,
                ),
                FrameItem::Text(t) => {
                    for glyph in &t.glyphs {
                        visit(glyph.span.0, glyph.span.1 as usize, x, y);
                        x += glyph.x_advance.at(t.size).to_pt();
                    }
                }
                _ => {}
            }
        }
    }
    let mut result = vec![];
    // Byte-to-column conversion can be expensive for long paragraphs.
    let mut previous = None;
    for (page, p) in doc.pages.iter().enumerate() {
        let size = p.frame.size();
        walk(&p.frame, 0., 0., &mut |span, delta, x, y| {
            if span.id() != Some(source.id()) {
                return;
            }
            let Some(range) = source.range(span) else {
                return;
            };
            let (line, column) = if markdown.is_empty() {
                let byte = (range.start + delta).min(range.end);
                let line = source.lines().byte_to_line(byte).unwrap_or(0);
                let column = match previous {
                    Some((last, row, col)) if line == row && last <= byte => source
                        .text()
                        .get(last..byte)
                        .map_or(col, |s| col + s.chars().count()),
                    _ => source.lines().byte_to_column(byte).unwrap_or(0),
                };
                previous = Some((byte, line, column));
                (line, column)
            } else {
                let i = markdown.partition_point(|(pos, _)| *pos <= range.start);
                if i == 0 {
                    return;
                }
                (markdown[i - 1].1, 0)
            };
            let y = (y / size.y.to_pt()) as f32;
            if !markdown.is_empty()
                && result
                    .last()
                    .is_some_and(|a: &Anchor| a.line == line && a.y == y && a.page == page)
            {
                return;
            }
            result.push(Anchor {
                line,
                column,
                page,
                x: (x / size.x.to_pt()) as f32,
                y,
                file: None,
            });
        });
    }
    result
}

// TeX's uncompressed SyncTeX stream uses scaled points. Poppler reports PDF points.
pub fn synctex(
    work: &Path,
    main: Option<&Path>,
    overlay: Option<&Path>,
    pages: usize,
) -> Vec<Anchor> {
    if pages == 0 {
        return vec![];
    }
    let Ok(data) = fs::read_to_string(work.join("aurora.synctex")) else {
        return vec![];
    };
    let mut sizes = vec![(0., 0.); pages];
    if let Some(tool) = crate::engine::find("pdfinfo") {
        if let Ok(info) = Command::new(tool)
            .args(["-f", "1", "-l", &pages.to_string()])
            .arg(work.join("aurora.pdf"))
            .output()
        {
            for line in String::from_utf8_lossy(&info.stdout).lines() {
                let fields: Vec<_> = line.split_whitespace().collect();
                if let ["Page", n, "size:", width, "x", height, ..] = fields.as_slice() {
                    let Some(index) = n.parse::<usize>().ok().and_then(|n| n.checked_sub(1)) else {
                        continue;
                    };
                    if let Some(size) = sizes.get_mut(index) {
                        *size = (
                            width.parse::<f32>().unwrap_or(0.),
                            height.parse::<f32>().unwrap_or(0.),
                        );
                    }
                }
            }
        }
    }
    let mut files = HashMap::new();
    let mut page = 0;
    let mut unit = 1.;
    let mut mag = 1000.;
    let mut offset_x = 0.;
    let mut offset = 0.;
    let mut last_y = 0.;
    let mut result = vec![];
    for row in data.lines() {
        if let Some(input) = row.strip_prefix("Input:") {
            let Some((tag, name)) = input.split_once(':') else {
                continue;
            };
            let p = Path::new(name);
            let file =
                if p == work.join("aurora.tex") || name == "./aurora.tex" || name == "aurora.tex" {
                    main.map(Path::to_owned)
                } else if let Some(root) = main.and_then(Path::parent) {
                    let path = overlay.and_then(|d| p.strip_prefix(d).ok()).unwrap_or(p);
                    let path = root.join(path);
                    if !path.starts_with(root) || path.extension().is_none_or(|s| s != "tex") {
                        continue;
                    }
                    Some(path)
                } else {
                    continue;
                };
            files.insert(tag, file);
        } else if let Some(n) = row.strip_prefix('{') {
            page = n.parse::<usize>().unwrap_or_default();
        } else if let Some(n) = row.strip_prefix("Unit:") {
            unit = n.parse().unwrap_or(1.);
        } else if let Some(n) = row.strip_prefix("Magnification:") {
            mag = n.parse().unwrap_or(1000.);
        } else if let Some(n) = row.strip_prefix("X Offset:") {
            offset_x = n.parse().unwrap_or(0.);
        } else if let Some(n) = row.strip_prefix("Y Offset:") {
            offset = n.parse().unwrap_or(0.);
        } else if page > 0
            && page <= pages
            && matches!(
                row.as_bytes().first(),
                Some(b'g' | b'x' | b'h' | b'k' | b'r')
            )
        {
            let mut parts = row[1..].split(':');
            let mut loc = parts.next().unwrap().split(',');
            let Some((u, v)) = parts.next().and_then(|p| p.split_once(',')) else {
                continue;
            };
            if let Ok(y) = v.parse::<f32>() {
                last_y = y;
            } else if v != "=" {
                continue;
            }
            let Some(file) = files.get(loc.next().unwrap()) else {
                continue;
            };
            let Some(line) = loc
                .next()
                .and_then(|s| s.parse::<usize>().ok())
                .and_then(|n| n.checked_sub(1))
            else {
                continue;
            };
            let (width, height) = sizes[page - 1];
            if width <= 0. || height <= 0. {
                continue;
            }
            let points = mag / 1000. / 65536. * 72. / 72.27;
            let y = (last_y * unit + offset) * points / height;
            if (0.01..0.99).contains(&y) {
                let x = (u.parse::<f32>().unwrap_or(0.) * unit + offset_x) * points / width;
                result.push(Anchor {
                    x: if x.is_finite() { x.clamp(0., 1.) } else { 0. },
                    column: loc
                        .next()
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or(1)
                        .saturating_sub(1),
                    file: file.clone(),
                    page: page - 1,
                    line,
                    y,
                });
            }
        }
    }
    result
}
