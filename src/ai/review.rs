//! Diff the requested range only. Every decision uses the original byte offsets,
//! so resolving changes out of order cannot shift or overwrite a later change.
use similar::{DiffTag, TextDiff};
use std::{
    ops::Range,
    time::{Duration, Instant},
};

pub struct Hunk {
    pub before: Range<usize>,
    pub after: Range<usize>,
    pub line: usize,
    pub removed: Vec<Range<usize>>,
    pub added: Vec<Range<usize>>,
    accepted: Option<bool>,
}

pub struct Review {
    pub original: String,
    pub proposed: String,
    pub hunks: Vec<Hunk>,
    pub index: usize,
}

fn offsets(parts: &[&str], start: usize) -> Vec<usize> {
    let mut positions = Vec::with_capacity(parts.len() + 1);
    positions.push(start);
    for part in parts {
        positions.push(positions.last().unwrap() + part.len());
    }
    positions
}

fn bytes(positions: &[usize], range: Range<usize>) -> Range<usize> {
    positions[range.start]..positions[range.end]
}

impl Review {
    pub fn new(original: String, range: Range<usize>, reply: &str) -> Self {
        let old = &original[range.clone()];
        let mut replacement = reply.replace("\r\n", "\n");
        if old.ends_with('\n') && !replacement.ends_with('\n') {
            replacement.push('\n');
        } else if !old.ends_with('\n') && replacement.ends_with('\n') {
            replacement.pop();
        }
        if original.contains("\r\n") && !original.replace("\r\n", "").contains('\n') {
            replacement = replacement.replace('\n', "\r\n");
        }
        let mut proposed = original.clone();
        proposed.replace_range(range.clone(), &replacement);
        let first_line = 1 + original[..range.start].matches('\n').count();
        let deadline = Instant::now() + Duration::from_millis(500);
        let diff = TextDiff::configure()
            .deadline(deadline)
            .diff_lines(old, &replacement);
        let before = offsets(diff.old_slices(), range.start);
        let after = offsets(diff.new_slices(), range.start);
        let mut hunks = vec![];
        for op in diff.ops().iter().filter(|op| op.tag() != DiffTag::Equal) {
            let (a, b) = (op.old_range(), op.new_range());
            // Two adjacent paragraphs rewritten independently deserve separate controls.
            let count = if a.len() == b.len() { a.len() } else { 1 };
            for i in 0..count {
                let left = bytes(
                    &before,
                    if count == 1 {
                        a.clone()
                    } else {
                        a.start + i..a.start + i + 1
                    },
                );
                let right = bytes(
                    &after,
                    if count == 1 {
                        b.clone()
                    } else {
                        b.start + i..b.start + i + 1
                    },
                );
                let mut hunk = Hunk {
                    line: first_line + a.start + i,
                    before: left,
                    after: right,
                    removed: vec![],
                    added: vec![],
                    accepted: None,
                };
                if Instant::now() < deadline {
                    let chars = TextDiff::configure().deadline(deadline).diff_chars(
                        &original[hunk.before.clone()],
                        &proposed[hunk.after.clone()],
                    );
                    let from = offsets(chars.old_slices(), 0);
                    let to = offsets(chars.new_slices(), 0);
                    for edit in chars.ops().iter().filter(|op| op.tag() != DiffTag::Equal) {
                        if !edit.old_range().is_empty() {
                            hunk.removed.push(bytes(&from, edit.old_range()));
                        }
                        if !edit.new_range().is_empty() {
                            hunk.added.push(bytes(&to, edit.new_range()));
                        }
                    }
                }
                hunks.push(hunk);
            }
        }
        Self {
            original,
            proposed,
            hunks,
            index: 0,
        }
    }

    pub fn current(&self) -> &Hunk {
        &self.hunks[self.index]
    }

    pub fn current_range(&self) -> Range<usize> {
        let mut range = self.current().before.clone();
        for h in self.hunks[..self.index]
            .iter()
            .filter(|h| h.accepted == Some(true))
        {
            range.start = range.start - h.before.len() + h.after.len();
            range.end = range.end - h.before.len() + h.after.len();
        }
        range
    }

    pub fn highlights(&self, added: bool) -> impl Iterator<Item = Range<usize>> + '_ {
        self.hunks.iter().flat_map(move |h| {
            let (offset, spans) = if added {
                (h.after.start, &h.added)
            } else {
                (h.before.start, &h.removed)
            };
            spans
                .iter()
                .map(move |span| offset + span.start..offset + span.end)
        })
    }

    pub fn remaining(&self) -> usize {
        self.hunks.iter().filter(|h| h.accepted.is_none()).count()
    }

    pub fn step(&mut self, direction: isize) {
        for _ in 0..self.hunks.len() {
            self.index =
                (self.index as isize + direction).rem_euclid(self.hunks.len() as isize) as usize;
            if self.current().accepted.is_none() {
                break;
            }
        }
    }

    pub fn resolve(&mut self, accept: bool, all: bool) {
        if all {
            for h in &mut self.hunks {
                h.accepted.get_or_insert(accept);
            }
        } else {
            self.hunks[self.index].accepted = Some(accept);
            self.step(1);
        }
    }

    pub fn expected(&self) -> String {
        let mut text = String::with_capacity(self.original.len());
        let mut start = 0;
        for h in self.hunks.iter().filter(|h| h.accepted == Some(true)) {
            text.push_str(&self.original[start..h.before.start]);
            text.push_str(&self.proposed[h.after.clone()]);
            start = h.before.end;
        }
        text.push_str(&self.original[start..]);
        text
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_and_character_highlights_use_utf8_offsets() {
        let before = "标题\n🌍温度很好。这是尾巴。";
        let start = "标题\n🌍".len();
        let mut review = Review::new(before.into(), start..start + "温度很好".len(), "温度较好");
        assert_eq!(review.original, before);
        assert_eq!(review.proposed, "标题\n🌍温度较好。这是尾巴。");
        let h = review.current();
        assert_eq!(h.line, 2);
        assert_eq!(
            &review.original[h.before.clone()][h.removed[0].clone()],
            "很"
        );
        assert_eq!(&review.proposed[h.after.clone()][h.added[0].clone()], "较");
        assert_eq!(
            &review.original[review.highlights(false).next().unwrap()],
            "很"
        );
        assert_eq!(
            &review.proposed[review.highlights(true).next().unwrap()],
            "较"
        );
        review.resolve(true, false);
        assert_eq!(review.expected(), "标题\n🌍温度较好。这是尾巴。");
    }

    #[test]
    fn rejecting_one_line_then_accepting_the_rest_preserves_rejected_text() {
        let old = "a\nb\nc\n";
        let mut r = Review::new(old.into(), 0..old.len(), "new a\nnew b\nnew c\n");
        assert_eq!(r.remaining(), 3);
        r.step(1);
        r.resolve(false, false);
        assert_eq!(r.expected(), old);
        r.resolve(true, true);
        assert_eq!(r.expected(), "new a\nb\nnew c\n");
        assert_eq!(r.remaining(), 0);
    }

    #[test]
    fn out_of_order_insert_delete_and_reject_never_shift_later_edits() {
        let old = "开头\n删除\n保留\n结尾";
        let mut r = Review::new(old.into(), 0..old.len(), "新增一行\n开头\n保留\n新结尾");
        assert_eq!(r.remaining(), 3);
        r.step(-1);
        r.resolve(true, false);
        assert_eq!(r.expected(), "开头\n删除\n保留\n新结尾");
        r.resolve(true, false);
        assert_eq!(r.expected(), "新增一行\n开头\n删除\n保留\n新结尾");
        assert_eq!(&r.expected()[r.current_range()], "删除\n");
        r.resolve(false, true);
        assert_eq!(r.expected(), "新增一行\n开头\n删除\n保留\n新结尾");
    }

    #[test]
    fn preserve_line_endings_and_selection_boundary() {
        let old = "abc\r\n原文\r\n下文";
        let end = "abc\r\n原文\r\n".len();
        let r = Review::new(old.into(), 0..end, "abc\n改文");
        assert_eq!(r.proposed, "abc\r\n改文\r\n下文");
        assert_eq!(r.remaining(), 1);
        assert_eq!(Review::new("abc".into(), 0..3, "abc\n").remaining(), 0);
    }
}
