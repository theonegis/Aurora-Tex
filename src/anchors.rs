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
    pub y: f32,
    pub file: Option<PathBuf>,
}

pub fn layout(doc: &PagedDocument, source: &Source, markdown: &[(usize, usize)]) -> Vec<Anchor> {
    fn walk(frame: &Frame, top: f64, visit: &mut impl FnMut(typst::syntax::Span, f64)) {
        for (pos, item) in frame.items() {
            let y = top + pos.y.to_pt();
            match item {
                FrameItem::Group(group) => {
                    walk(&group.frame, y + group.transform.ty.to_pt(), visit)
                }
                FrameItem::Text(text) => {
                    let mut last = None;
                    for glyph in &text.glyphs {
                        if last != Some(glyph.span.0) {
                            visit(glyph.span.0, y);
                            last = Some(glyph.span.0);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let mut result = vec![];
    for (page, p) in doc.pages.iter().enumerate() {
        let height = p.frame.size().y.to_pt();
        walk(&p.frame, 0., &mut |span, y| {
            if span.id() != Some(source.id()) {
                return;
            }
            let Some(range) = source.range(span) else {
                return;
            };
            let line = if markdown.is_empty() {
                source.lines().byte_to_line(range.start).unwrap_or(0)
            } else {
                let i = markdown.partition_point(|(pos, _)| *pos <= range.start);
                if i == 0 {
                    return;
                }
                markdown[i - 1].1
            };
            result.push(Anchor {
                line,
                page,
                y: (y / height) as f32,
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
    let mut heights = vec![0.; pages];
    if let Some(tool) = crate::engine::find("pdfinfo") {
        if let Ok(info) = Command::new(tool)
            .args(["-f", "1", "-l", &pages.to_string()])
            .arg(work.join("aurora.pdf"))
            .output()
        {
            for line in String::from_utf8_lossy(&info.stdout).lines() {
                let fields: Vec<_> = line.split_whitespace().collect();
                if let ["Page", n, "size:", _, "x", height, ..] = fields.as_slice() {
                    if let Some(h) =
                        heights.get_mut(n.parse::<usize>().unwrap_or(0).wrapping_sub(1))
                    {
                        *h = height.parse::<f32>().unwrap_or(0.);
                    }
                }
            }
        }
    }
    let mut files = HashMap::new();
    let mut page = 0;
    let mut unit = 1.;
    let mut mag = 1000.;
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
            let Some((_, v)) = parts.next().and_then(|p| p.split_once(',')) else {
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
            let y =
                (last_y * unit + offset) * mag / 1000. / 65536. * 72. / 72.27 / heights[page - 1];
            if (0.01..0.99).contains(&y) {
                result.push(Anchor {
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
