//! Keep common TeX constructs indivisible during word-level comparison.
use std::time::Instant;
use unicode_segmentation::UnicodeSegmentation;

fn group_end(text: &str, open: char, close: char) -> Option<usize> {
    let mut depth = 0;
    let mut escaped = false;
    for (i, ch) in text.char_indices() {
        if escaped {
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == open {
            depth += 1;
        } else if ch == close {
            depth -= 1;
            if depth == 0 {
                return Some(i + ch.len_utf8());
            }
        }
    }
    None
}

fn tex_len(text: &str) -> usize {
    for (start, end) in [("$$", "$$"), ("$", "$"), (r"\(", r"\)"), (r"\[", r"\]")] {
        if let Some(rest) = text.strip_prefix(start) {
            for (i, _) in rest.match_indices(end) {
                if rest[..i].bytes().rev().take_while(|b| *b == b'\\').count() % 2 == 0 {
                    return start.len() + i + end.len();
                }
            }
            return start.len();
        }
    }
    let mut n = 1 + text[1..]
        .bytes()
        .take_while(u8::is_ascii_alphabetic)
        .count();
    if n == 1 {
        return 1 + text[1..].chars().next().map_or(0, char::len_utf8);
    }
    let environment = matches!(&text[..n], r"\begin" | r"\end");
    if text[n..].starts_with('*') {
        n += 1;
    }
    loop {
        let (open, close) = match text[n..].chars().next() {
            Some('{') => ('{', '}'),
            Some('[') => ('[', ']'),
            _ => break,
        };
        let Some(len) = group_end(&text[n..], open, close) else {
            break;
        };
        n += len;
        if environment {
            break;
        }
    }
    n
}

pub(super) fn words(mut text: &str, latex: bool, deadline: Instant) -> Vec<&str> {
    let mut tokens = Vec::new();
    while !text.is_empty() {
        if Instant::now() >= deadline {
            tokens.push(text);
            break;
        }
        let plain = if latex {
            text.find(['\\', '$']).unwrap_or(text.len())
        } else {
            text.len()
        };
        if plain > 0 {
            tokens.extend(text[..plain].split_word_bounds());
            text = &text[plain..];
        } else {
            let len = tex_len(text);
            tokens.push(&text[..len]);
            text = &text[len..];
        }
    }
    tokens
}

pub(super) fn environment(text: &str, begin: bool) -> Option<&str> {
    let name = text
        .trim()
        .strip_prefix(if begin { r"\begin{" } else { r"\end{" })?
        .strip_suffix('}')?;
    (!name.is_empty() && !name.contains(['{', '}'])).then_some(name)
}

// Preserve every byte, including spaces and CRLF. Sentence boundaries inside
// TeX arguments and display math cannot split a decision across two blocks.
pub(super) fn sentences(text: &str, latex: bool, deadline: Instant) -> Vec<&str> {
    if !latex {
        return text.split_sentence_bounds().collect();
    }
    let mut tokens = words(text, true, deadline).into_iter();
    let mut end = 0;
    let mut start = 0;
    let mut sentences = vec![];
    for (i, _) in text.split_sentence_bound_indices().skip(1) {
        while end < i {
            let Some(word) = tokens.next() else { break };
            end += word.len();
        }
        if i == end {
            sentences.push(&text[start..i]);
            start = i;
        }
    }
    if start < text.len() {
        sentences.push(&text[start..]);
    }
    sentences
}
