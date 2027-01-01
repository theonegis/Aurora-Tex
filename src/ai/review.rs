//! Immutable input snapshots, with local decisions grouped independently of
//! their byte positions. No approval changes the document until Apply.
use super::tokens;
use similar::{DiffTag, TextDiff};
use std::{
    collections::HashMap,
    ops::Range,
    time::{Duration, Instant},
};

pub struct Block {
    pub before: Range<usize>,
    pub after: Range<usize>,
    pub line: usize,
    pub edits: Range<usize>,
}

pub struct Edit {
    pub before: Range<usize>,
    pub after: Range<usize>,
    pub block: usize,
    pub group: usize,
}

pub struct Change {
    pub first: usize,
    pub partner: Option<usize>,
    pub latex: bool,
    pub accepted: Option<bool>,
}

pub struct Review {
    pub original: String,
    pub proposed: String,
    pub blocks: Vec<Block>,
    pub edits: Vec<Edit>,
    pub changes: Vec<Change>,
    pub index: usize,
    pub range: Range<usize>,
    history: Vec<Vec<usize>>,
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
    #[cfg(test)]
    pub fn new(original: String, range: Range<usize>, reply: &str) -> Self {
        Self::compare(original, range, reply, false)
    }

    pub fn compare(original: String, range: Range<usize>, reply: &str, latex: bool) -> Self {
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
        let left_sentences = tokens::sentences(old, latex, deadline);
        let right_sentences = tokens::sentences(&replacement, latex, deadline);
        let mut lines = vec![first_line];
        for sentence in &left_sentences {
            lines.push(lines.last().unwrap() + sentence.matches('\n').count());
        }
        let diff = TextDiff::configure()
            .deadline(deadline)
            .diff_slices(&left_sentences, &right_sentences);
        let before = offsets(diff.old_slices(), range.start);
        let after = offsets(diff.new_slices(), range.start);
        let mut blocks = Vec::new();
        let mut edits = Vec::new();
        for op in diff.ops().iter().filter(|op| op.tag() != DiffTag::Equal) {
            let (a, b) = (op.old_range(), op.new_range());
            let count = if a.len() == b.len() { a.len() } else { 1 };
            for i in 0..count {
                let part = |r: &Range<usize>| {
                    if count == 1 {
                        r.clone()
                    } else {
                        r.start + i..r.start + i + 1
                    }
                };
                let left = bytes(&before, part(&a));
                let right = bytes(&after, part(&b));
                let start = edits.len();
                let mut push = |before, after| {
                    edits.push(Edit {
                        before,
                        after,
                        block: blocks.len(),
                        group: 0,
                    })
                };
                if left.is_empty() || right.is_empty() || Instant::now() >= deadline {
                    push(left.clone(), right.clone());
                } else {
                    let l = tokens::words(&original[left.clone()], latex, deadline);
                    let r = tokens::words(&proposed[right.clone()], latex, deadline);
                    let from = offsets(&l, left.start);
                    let to = offsets(&r, right.start);
                    let words = TextDiff::configure().deadline(deadline).diff_slices(&l, &r);
                    for edit in words.ops().iter().filter(|e| e.tag() != DiffTag::Equal) {
                        push(bytes(&from, edit.old_range()), bytes(&to, edit.new_range()));
                    }
                }
                blocks.push(Block {
                    before: left,
                    after: right,
                    line: lines[a.start + i],
                    edits: start..edits.len(),
                });
            }
        }
        let mut review = Self {
            original,
            proposed,
            range,
            blocks,
            edits,
            changes: vec![],
            history: vec![],
            index: 0,
        };
        review.group_changes(latex);
        review
    }

    // Link only unambiguous pairs. Each piece stays in source order so unrelated
    // decisions between the two ends still compose correctly.
    fn group_changes(&mut self, latex: bool) {
        let mut moves: HashMap<&str, (Vec<usize>, Vec<usize>)> = HashMap::new();
        let mut environments = vec![];
        let mut pairs = HashMap::new();
        for (i, edit) in self.edits.iter().enumerate() {
            let a = self.original[edit.before.clone()].trim();
            let b = self.proposed[edit.after.clone()].trim();
            if latex {
                if let (Some(old), Some(new)) =
                    (tokens::environment(a, true), tokens::environment(b, true))
                {
                    environments.push((old, new, i));
                } else if let (Some(old), Some(new)) =
                    (tokens::environment(a, false), tokens::environment(b, false))
                {
                    if let Some((x, y, j)) = environments.pop() {
                        if (old, new) == (x, y) {
                            pairs.insert(j, i);
                        }
                    }
                }
            }
            if a.is_empty() == b.is_empty() {
                continue;
            }
            let text = if a.is_empty() { b } else { a };
            let citation = latex
                && text.starts_with('\\')
                && text.split('{').next().is_some_and(|s| s.contains("cite"))
                && text.ends_with('}');
            if citation
                || text.ends_with(['.', '!', '?', '。', '！', '？']) && text.chars().count() >= 4
            {
                let (removed, added) = moves.entry(text).or_default();
                if a.is_empty() {
                    added.push(i);
                } else {
                    removed.push(i);
                }
            }
        }
        for (removed, added) in moves.values() {
            if let ([i], [j]) = (&removed[..], &added[..]) {
                pairs.insert(*i.min(j), *i.max(j));
            }
        }
        let mut linked = HashMap::new();
        for (i, edit) in self.edits.iter_mut().enumerate() {
            if let Some(group) = linked.remove(&i) {
                edit.group = group;
                continue;
            }
            edit.group = self.changes.len();
            let partner = pairs.get(&i).copied();
            if let Some(other) = partner {
                linked.insert(other, edit.group);
            }
            let tex = latex
                && (self.original[edit.before.clone()].contains(['\\', '$'])
                    || self.proposed[edit.after.clone()].contains(['\\', '$']));
            self.changes.push(Change {
                first: i,
                partner,
                latex: tex,
                accepted: None,
            });
        }
    }

    pub fn current(&self) -> &Change {
        &self.changes[self.index]
    }
    pub fn remaining(&self) -> usize {
        self.changes.iter().filter(|h| h.accepted.is_none()).count()
    }
    pub fn accepted(&self) -> usize {
        self.changes
            .iter()
            .filter(|h| h.accepted == Some(true))
            .count()
    }
    pub fn latex_count(&self) -> usize {
        self.changes
            .iter()
            .filter(|h| h.latex && h.accepted.is_none())
            .count()
    }
    pub fn step(&mut self, direction: isize, tex_only: bool) {
        for _ in 0..self.changes.len() {
            self.index =
                (self.index as isize + direction).rem_euclid(self.changes.len() as isize) as usize;
            if self.current().accepted.is_none() && (!tex_only || self.current().latex) {
                break;
            }
        }
    }

    pub fn decide(&mut self, accept: bool, all: bool) {
        if self.current().accepted.is_some() {
            return;
        }
        let mut batch = vec![self.index];
        if all {
            batch.extend(
                self.changes
                    .iter()
                    .enumerate()
                    .filter_map(|(i, h)| (i != self.index && h.accepted.is_none()).then_some(i)),
            );
        }
        for &i in &batch {
            self.changes[i].accepted = Some(accept);
        }
        self.history.push(batch);
        self.step(1, false);
    }

    pub fn undo(&mut self) {
        if let Some(batch) = self.history.pop() {
            self.index = batch[0];
            for i in batch {
                self.changes[i].accepted = None;
            }
        }
    }

    // Only the requested range is ever written. Pending edits keep their source text.
    pub fn merged(&self) -> String {
        let mut text = String::new();
        let mut start = self.range.start;
        for e in &self.edits {
            if self.changes[e.group].accepted == Some(true) {
                text.push_str(&self.original[start..e.before.start]);
                text.push_str(&self.proposed[e.after.clone()]);
                start = e.before.end;
            }
        }
        text.push_str(&self.original[start..self.range.end]);
        text
    }

    pub fn preview(&self) -> String {
        let mut full = self.original.clone();
        full.replace_range(self.range.clone(), &self.merged());
        full
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_and_character_highlights_use_utf8_offsets() {
        let before = "标题\n🌍温度很好。这是尾巴。";
        let start = "标题\n🌍".len();
        let mut r = Review::new(before.into(), start..start + "温度很好".len(), "温度较好");
        assert_eq!(r.blocks[0].line, 2);
        let e = &r.edits[0];
        assert_eq!(&r.original[e.before.clone()], "很");
        assert_eq!(&r.proposed[e.after.clone()], "较");
        r.decide(true, false);
        assert_eq!(r.preview(), "标题\n🌍温度较好。这是尾巴。");
        assert_eq!(r.original, before);
    }

    #[test]
    fn rejecting_one_word_then_accepting_the_rest_preserves_rejected_text() {
        let old = "We saw the trees and suggest a cause.";
        let mut r = Review::new(
            old.into(),
            0..old.len(),
            "We spotted the trees and propose a cause.",
        );
        assert_eq!(r.remaining(), 2);
        r.step(1, false);
        r.decide(false, false);
        assert_eq!(r.preview(), old);
        r.decide(true, true);
        assert_eq!(r.preview(), "We spotted the trees and suggest a cause.");
        assert_eq!(r.remaining(), 0);
        r.undo();
        assert_eq!(r.remaining(), 1);
        r.undo();
        assert_eq!(r.remaining(), 2);
        r.decide(true, true);
        assert_eq!(r.preview(), r.proposed);
        r.undo();
        assert_eq!(r.preview(), old);
    }

    #[test]
    fn out_of_order_insert_delete_and_reject_never_shift_later_edits() {
        let old = "开头\n删除\n保留\n结尾";
        let mut r = Review::new(old.into(), 0..old.len(), "新增一行\n开头\n保留\n新结尾");
        assert_eq!(r.remaining(), 3);
        r.step(-1, false);
        r.decide(true, false);
        assert_eq!(r.preview(), "开头\n删除\n保留\n新结尾");
        r.decide(true, false);
        r.decide(false, true);
        assert_eq!(r.preview(), "新增一行\n开头\n删除\n保留\n新结尾");
    }

    #[test]
    fn preserve_line_endings_and_selection_boundary() {
        let old = "abc\r\n原文\r\n下文";
        let end = "abc\r\n原文\r\n".len();
        let mut r = Review::new(old.into(), 0..end, "abc\n改文");
        assert_eq!(r.proposed, "abc\r\n改文\r\n下文");
        assert_eq!(r.remaining(), 1);
        r.decide(true, false);
        assert_eq!(r.preview(), r.proposed);
        assert_eq!(Review::new("abc".into(), 0..3, "abc\n").remaining(), 0);
    }

    #[test]
    fn paired_environment_and_atomic_formula_are_separate_from_prose() {
        let old = r"\begin{equation}
Old value $x^{2}+y$.
\end{equation}";
        let new = r"\begin{align}
New value $x^{3}-z$.
\end{align}";
        let mut r = Review::compare(old.into(), 0..old.len(), new, true);
        assert_eq!(r.remaining(), 3);
        assert_eq!(r.latex_count(), 2);
        assert!(r.current().partner.is_some());
        r.decide(true, false);
        assert_eq!(r.preview(), old.replace("equation", "align"));
        r.step(1, true);
        assert_eq!(
            &r.original[r.edits[r.current().first].before.clone()],
            "$x^{2}+y$"
        );
        r.decide(false, false);
        r.decide(true, true);
        assert_eq!(r.preview(), new.replace("$x^{3}-z$", "$x^{2}+y$"));
    }

    #[test]
    fn sentence_moves_and_word_edits_have_independent_decisions() {
        let old = "天空晴朗。风力很小。气温偏高。湿度正常。";
        let new = "风力很小。天空晴朗。气温偏高。湿度较低。";
        let mut review = Review::new(old.into(), 0..old.len(), new);
        assert_eq!(review.remaining(), 2);
        assert!(review.current().partner.is_some());
        review.decide(false, false);
        review.decide(true, false);
        assert_eq!(review.preview(), "天空晴朗。风力很小。气温偏高。湿度较低。");
        review.undo();
        review.undo();
        review.decide(true, true);
        assert_eq!(review.preview(), new);
    }

    #[test]
    fn display_math_spanning_newlines_is_one_edit() {
        let old = r"Intro.
\[
x^{2} + y
\]
End.";
        let new = old.replace("x^{2} + y", "x^{3} - z");
        let r = Review::compare(old.into(), 0..old.len(), &new, true);
        assert_eq!(r.remaining(), 1);
        assert_eq!(r.latex_count(), 1);
        assert_eq!(r.blocks[0].line, 2);
    }

    #[test]
    fn moving_a_citation_never_creates_a_duplicate() {
        let old = r"One \cite{paper} two three four.";
        let new = r"One two three \cite{paper} four.";
        let mut r = Review::compare(old.into(), 0..old.len(), new, true);
        assert_eq!(r.remaining(), 1);
        assert!(r.current().partner.is_some());
        r.decide(true, false);
        assert_eq!(r.preview(), new);
        r.undo();
        r.decide(false, false);
        assert_eq!(r.preview(), old);
    }
}
