//! Local, syntax-aware completions. Open buffers override the on-disk label index.
use super::*;
use gpui_component::{input::CompletionProvider, Rope, RopeExt};
use lsp_types::{
    CompletionContext, CompletionItem, CompletionResponse, CompletionTextEdit, TextEdit,
};
use regex::Regex;
use std::{collections::BTreeSet, sync::LazyLock};

pub struct Provider(pub Format, pub WeakEntity<Workspace>);
static TEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\label\s*\{([^{}]+)\}").unwrap());
static TYP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<([\w.:-]+)>").unwrap());
pub fn labels(f: Format, source: &str) -> Vec<String> {
    let re = match f {
        Format::Typst => &*TYP,
        Format::Latex => &*TEX,
        _ => return vec![],
    };
    source
        .lines()
        .flat_map(|line| {
            let line = line
                .split(if f == Format::Latex { "%" } else { "//" })
                .next()
                .unwrap();
            re.captures_iter(line).map(|cap| cap[1].to_owned())
        })
        .collect()
}
const COMMANDS:&str="section subsection subsubsection chapter paragraph begin end documentclass usepackage title author date maketitle tableofcontents textbf textit emph footnote label ref eqref pageref autoref cite citep citet parencite textcite addbibresource bibliography bibliographystyle printbibliography includegraphics caption input include item centering newpage clearpage frac sqrt sum int left right mathrm mathbf alpha beta gamma delta theta lambda pi sigma omega";
const ENV:&str="equation equation* align align* figure table tabular itemize enumerate description abstract document center minipage matrix pmatrix cases proof theorem quote verbatim";
const FUNCTIONS:&str="heading text strong emph underline highlight align block box grid image figure table link footnote cite bibliography outline page pagebreak columns list enum rect line place set let show import include";
#[derive(PartialEq, Debug, Clone, Copy)]
enum Kind {
    Cmd,
    Begin,
    End,
    Ref,
    Cite,
    At,
    Function,
}
fn context(f: Format, line: &str) -> Option<(Kind, &str)> {
    use Kind::*;
    let (kind, q) = match f {
        Format::Latex => {
            let tail = line.rsplit_once('\\')?.1;
            if let Some((cmd, arg)) = tail.split_once('{') {
                let name = cmd.split('[').next()?.trim_end_matches('*');
                let kind = match name {
                    "begin" => Begin,
                    "end" => End,
                    "ref" | "eqref" | "autoref" | "pageref" | "cref" | "Cref" => Ref,
                    name if name.contains("cite") => Cite,
                    _ => return None,
                };
                (kind, arg.rsplit(',').next()?.trim_start())
            } else {
                (Cmd, tail)
            }
        }
        Format::Typst | Format::Markdown => {
            let i = line.rfind(['#', '@'])?;
            match &line[i..i + 1] {
                "#" if f == Format::Typst => (Function, &line[i + 1..]),
                "@" if !line[..i].ends_with(char::is_alphanumeric) => (At, &line[i + 1..]),
                _ => return None,
            }
        }
    };
    q.chars()
        .all(|c| c.is_alphanumeric() || "_-.:*".contains(c))
        .then_some((kind, q))
}
impl CompletionProvider for Provider {
    fn is_completion_trigger(&self, _: usize, s: &str, _: &mut Context<InputState>) -> bool {
        s.len() < 128
    }
    fn completions(
        &self,
        text: &Rope,
        offset: usize,
        _: CompletionContext,
        _: &mut Window,
        cx: &mut Context<InputState>,
    ) -> Task<anyhow::Result<CompletionResponse>> {
        use Kind::*;
        let end = text.offset_to_position(offset);
        let line = text
            .slice(text.line_start_offset(end.line as usize)..offset)
            .to_string();
        let Some((kind, q)) = context(self.0, &line) else {
            return Task::ready(Ok(CompletionResponse::Array(vec![])));
        };
        let range = lsp_types::Range::new(text.offset_to_position(offset - q.len()), end);
        let closed = text.slice(offset..).chars().next() == Some('}');
        let f = self.0;
        let weak = self.1.clone();
        let q = q.to_owned();
        cx.spawn(async move |_, cx| {
            let mut names = vec![];
            let words = match kind {
                Cmd => COMMANDS,
                Function => FUNCTIONS,
                Begin | End => ENV,
                _ => "",
            };
            names.extend(words.split_whitespace().map(str::to_owned));
            if words.is_empty() {
                names = weak.read_with(cx, |app, cx| {
                    let mut set = BTreeSet::new();
                    if kind != Cite && f != Format::Markdown {
                        for (path, key) in &app.library.index.labels {
                            if Format::detect(path) == Some(f) && app.document_at(path).is_none() {
                                set.insert(key.clone());
                            }
                        }
                        for doc in app.documents().filter(|d| {
                            d.format == f
                                && (d.id == app.id
                                    || d.path
                                        .as_ref()
                                        .is_some_and(|p| app.project.files.contains(p)))
                        }) {
                            set.extend(labels(f, &doc.editor.read(cx).value()));
                        }
                    }
                    if kind != Ref {
                        set.extend(app.library.index.entries.iter().map(|e| e.key.clone()));
                    }
                    set.into_iter().collect()
                })?;
            }
            let items = names
                .into_iter()
                .filter(|s| s.starts_with(&q))
                .take(80)
                .map(|label| {
                    let new_text = match kind {
                        Begin if !closed => format!("{label}}}\n\n\\end{{{label}}}"),
                        End | Cite | Ref if !closed => format!("{label}}}"),
                        Cmd if matches!(
                            label.as_str(),
                            "begin"
                                | "end"
                                | "ref"
                                | "eqref"
                                | "cite"
                                | "parencite"
                                | "autoref"
                                | "pageref"
                                | "citep"
                                | "citet"
                                | "textcite"
                        ) && label != q =>
                        {
                            format!("{label}{{")
                        }
                        _ => label.clone(),
                    };
                    CompletionItem {
                        label,
                        filter_text: Some(q.clone()),
                        text_edit: Some(CompletionTextEdit::Edit(TextEdit { range, new_text })),
                        ..Default::default()
                    }
                })
                .collect();
            Ok(CompletionResponse::Array(items))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{context, labels, Kind};
    use crate::{project::Project, Format, Root, Workspace};
    use gpui::{AppContext, TestAppContext};
    #[test]
    fn contexts() {
        assert_eq!(
            context(Format::Latex, r"文\begin{ali"),
            Some((Kind::Begin, "ali"))
        );
        assert_eq!(
            context(Format::Latex, r"\parencite[p. 2]{one, tan"),
            Some((Kind::Cite, "tan"))
        );
        assert_eq!(
            context(Format::Latex, r"\eqref{eq:中"),
            Some((Kind::Ref, "eq:中"))
        );
        assert_eq!(
            context(Format::Typst, "中文 #hea"),
            Some((Kind::Function, "hea"))
        );
        assert_eq!(
            labels(Format::Latex, r"\label{fig:中文} %\label{skip}"),
            ["fig:中文"]
        );
        assert_eq!(labels(Format::Typst, "= Title <sec>"), ["sec"]);
    }
    #[gpui::test]
    fn input_and_library(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| Workspace::new(w, cx));
            view = Some(app.clone());
            Root::new(app, w, cx)
        });
        let view = view.unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("refs.bib"),
            "@book{tan2026,title={中文论文},author={Tan, Zhenyu},year={2026}}",
        )
        .unwrap();
        std::fs::write(dir.path().join("intro.tex"), r"\label{sec:intro}").unwrap();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.settings.latex_auto = false;
                app.project = Project::scan(dir.path().into()).unwrap();
                app.load(None, Format::Latex, String::new(), w, cx);
            })
        });
        cx.run_until_parked();
        cx.update(|_, cx| assert_eq!(view.read(cx).library.index.entries[0].title, "中文论文"));
        for (input, expected) in [
            (r"论文\sec", r"论文\section"),
            (r" \ref{sec:", r"\ref{sec:intro}"),
            (r" \cite{ta", r"\cite{tan2026}"),
            (r" \begin{equ", "\\begin{equation}\n\n\\end{equation}"),
        ] {
            cx.simulate_input(input);
            cx.run_until_parked();
            cx.simulate_keystrokes("enter");
            cx.run_until_parked();
            cx.update(|_, cx| {
                let text = view.read(cx).editor.read(cx).value();
                assert!(text.ends_with(expected), "{text:?}");
            });
        }
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.handle(crate::Command::Tab(crate::Tab::Library), w, cx);
            })
        });
        cx.run_until_parked();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.cite(0, w, cx);
                assert!(app.editor.read(cx).value().ends_with(r"\cite{tan2026}"));
                app.settings.typst_cli = None;
                app.load(None, Format::Typst, String::new(), w, cx);
            })
        });
        cx.run_until_parked();
        cx.simulate_input("#hea");
        cx.run_until_parked();
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        cx.update(|_, cx| assert_eq!(view.read(cx).editor.read(cx).value().as_str(), "#heading"));
    }
}
