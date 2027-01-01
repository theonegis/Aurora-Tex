//! A small structured editor inside the existing formula picker. The document
//! remains unchanged until the user commits one replacement.
use crate::{
    header::glyph,
    view::{column, row, spacer},
    Command, Format, Workspace,
};
use gpui::{prelude::FluentBuilder, *};
use gpui_component::input::{Input, InputEvent, InputState};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Shape {
    Fraction,
    Root,
    Power,
    Index,
    Sum,
    Integral,
}

use Shape::*;

const SHAPES: [(Shape, &str); 6] = [
    (Fraction, "分式"),
    (Root, "根式"),
    (Power, "上标"),
    (Index, "下标"),
    (Sum, "求和"),
    (Integral, "积分"),
];

// Field 0 is the expression (or the selected source). Switching structures
// retains the user's input, including fields not visible in the new one.
const LABELS: [&str; 7] = ["表达式", "分母", "指数", "下标", "下限", "上限", "变量"];

impl Shape {
    fn fields(self) -> &'static [usize] {
        match self {
            Fraction => &[0, 1],
            Root => &[0],
            Power => &[0, 2],
            Index => &[0, 3],
            Sum => &[4, 5, 0],
            Integral => &[4, 5, 0, 6],
        }
    }

    // Reopen simple formulas emitted by this editor. If separators could
    // be nested inside an operand, keep the entire selection as an expression.
    fn unpack(self, format: Format, body: &str) -> Option<[&str; 7]> {
        let template = self.source(format, &["□"; 7]);
        let mut parts = template.split('□');
        let mut rest = body.strip_prefix(parts.next()?)?;
        let mut values = [""; 7];
        for (&slot, delimiter) in self.fields().iter().zip(parts) {
            let (mut value, tail) = if delimiter.is_empty() {
                (rest, "")
            } else {
                rest.split_once(delimiter)?
            };
            if format == Format::Typst && matches!(self, Power | Index) && slot == 0 {
                if let Some(inner) = value.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
                    value = inner;
                }
            }
            if value.is_empty() || value.trim() != value || value.contains(['{', '}', '(', ')']) {
                return None;
            }
            values[slot] = value;
            rest = tail;
        }
        (self.source(format, &values) == body).then_some(values)
    }

    fn source(self, format: Format, values: &[&str; 7]) -> String {
        let [body, denominator, exponent, index, low, high, variable] = *values;
        match (format, self) {
            (Format::Typst, Fraction) => format!("frac({body}, {denominator})"),
            (Format::Typst, Root) => format!("sqrt({body})"),
            (Format::Typst, Power | Index) => {
                let op = if self == Power { '^' } else { '_' };
                let arg = if self == Power { exponent } else { index };
                let base = if body.chars().count() > 1 {
                    format!("({body})")
                } else {
                    body.to_string()
                };
                format!("{base}{op}({arg})")
            }
            (Format::Typst, Sum) => format!("sum_({low})^({high}) {body}"),
            (Format::Typst, Integral) => format!("integral_({low})^({high}) {body} dif {variable}"),
            (_, Fraction) => format!(r"\frac{{{body}}}{{{denominator}}}"),
            (_, Root) => format!(r"\sqrt{{{body}}}"),
            (_, Power) => format!("{{{body}}}^{{{exponent}}}"),
            (_, Index) => format!("{{{body}}}_{{{index}}}"),
            (_, Sum) => format!(r"\sum_{{{low}}}^{{{high}}} {body}"),
            (_, Integral) => format!(r"\int_{{{low}}}^{{{high}}} {body}\,d{variable}"),
        }
    }
}

pub struct Draft {
    original: SharedString,
    range: Range<usize>,
    format: Format,
    shape: Shape,
    display: Option<bool>,
    inputs: [Entity<InputState>; 7],
    _events: Vec<Subscription>,
}

impl Draft {
    fn missing(&self, cx: &App) -> Option<usize> {
        self.shape
            .fields()
            .iter()
            .copied()
            .find(|i| self.inputs[*i].read(cx).value().trim().is_empty())
    }

    fn focus(&self, w: &mut Window, cx: &App) {
        let i = self.missing(cx).unwrap_or(0);
        self.inputs[i].read(cx).focus_handle(cx).focus(w);
    }

    fn source(&self, cx: &App) -> String {
        let values = self.inputs.each_ref().map(|input| input.read(cx).value());
        let body = self.shape.source(
            self.format,
            &values.each_ref().map(|value| {
                if value.trim().is_empty() {
                    "□"
                } else {
                    value.trim()
                }
            }),
        );
        match (self.display, self.format) {
            (None, _) => body,
            (Some(false), _) => format!("${body}$"),
            (Some(true), Format::Latex) => format!(r"\[{body}\]"),
            (Some(true), Format::Markdown) => format!("$$\n{body}\n$$"),
            (Some(true), Format::Typst) => format!("$ {body} $"),
        }
    }
}

impl Workspace {
    pub fn open_formula(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let input = self.editor.read(cx);
        if input.is_composing() {
            self.status = "请先完成输入法选词。".into();
            return;
        }
        let original = input.value();
        let range = input.selected_byte_range();
        let format = self.format;
        let mut body = &original[range.clone()];
        let mut display = (!super::in_formula(format, &original[..range.start])).then_some(false);
        if display.is_some() {
            for (start, end, block) in [
                (r"\[", r"\]", true),
                (r"\(", r"\)", false),
                ("$$", "$$", true),
                ("$", "$", false),
            ] {
                if let Some(inner) = body.strip_prefix(start).and_then(|v| v.strip_suffix(end)) {
                    display = Some(
                        block
                            || (format == Format::Typst
                                && inner.starts_with(' ')
                                && inner.ends_with(' ')),
                    );
                    body = inner.trim();
                    break;
                }
            }
        }
        if body.contains(['\r', '\n', '$']) {
            self.status = "请只选择一个单行公式或表达式。".into();
            return;
        }
        let (shape, values) = SHAPES
            .iter()
            .find_map(|(shape, _)| shape.unpack(format, body).map(|values| (*shape, values)))
            .unwrap_or((Fraction, [body, "", "", "", "", "", ""]));
        let mut events = Vec::new();
        let inputs =
            std::array::from_fn(|i| {
                let field = cx.new(|cx| {
                    InputState::new(w, cx)
                        .default_value(values[i].to_owned())
                        .placeholder(self.tr(LABELS[i]))
                        .validate(|text, _| !text.contains(['\r', '\n', '$']))
                });
                events.push(
                    cx.subscribe_in(&field, w, |app, _, event: &InputEvent, w, cx| match event {
                        InputEvent::Change => cx.notify(),
                        InputEvent::PressEnter { .. } => app.handle(Command::ApplyFormula, w, cx),
                        _ => {}
                    }),
                );
                field
            });
        let draft = Draft {
            original,
            range,
            format,
            shape,
            display,
            inputs,
            _events: events,
        };
        self.panels[1] = true;
        self.preferences = false;
        self.math_open = true;
        draft.focus(w, cx);
        self.formula = Some(draft);
    }

    pub fn apply_formula(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(draft) = &self.formula else { return };
        if draft.inputs.iter().any(|e| e.read(cx).is_composing()) {
            return;
        }
        if draft.missing(cx).is_some() {
            draft.focus(w, cx);
            return;
        }
        let editor = self.editor.read(cx);
        if editor.is_composing() || editor.value() != draft.original || self.format != draft.format
        {
            self.status = "文稿已变化，请重新选择公式。".into();
            self.dismiss(w, cx);
            return;
        }
        let source = draft.source(cx);
        let range = draft.range.clone();
        self.editor
            .update(cx, |e, cx| e.replace_bytes(range, &source, w, cx));
        self.dismiss(w, cx);
    }

    pub fn formula_panel(&self, draft: &Draft, cx: &Context<Self>) -> Div {
        let accent = self.settings.header_accent();
        let hover = self.hover_fill();
        let top =
            row()
                .child(
                    row()
                        .id("formula-back")
                        .cursor_pointer()
                        .text_color(accent)
                        .text_sm()
                        .gap_1()
                        .child(glyph("tabler/chevron-left", 15., accent))
                        .child(self.tr("公式与符号"))
                        .on_click(cx.listener(|app, _, w, cx| {
                            app.formula = None;
                            app.focus_work_area(w, cx);
                            cx.notify();
                        })),
                )
                .child(spacer())
                .when_some(draft.display, |v, display| {
                    v.child(self.joined(
                        28.,
                        [(false, "行内公式"), (true, "独立公式")].into_iter().map(
                            |(block, title)| {
                                row()
                                    .id(("formula-mode", block as usize))
                                    .debug_selector(move || {
                                        format!("formula-mode-{}", block as usize)
                                    })
                                    .px_3()
                                    .text_sm()
                                    .cursor_pointer()
                                    .when_else(
                                        block == display,
                                        |v| v.bg(self.tint()).text_color(accent),
                                        |v| v.hover(move |v| v.bg(hover)),
                                    )
                                    .child(self.tr(title))
                                    .on_click(cx.listener(move |app, _, _, cx| {
                                        if let Some(draft) = &mut app.formula {
                                            draft.display = Some(block);
                                            cx.notify();
                                        }
                                    }))
                            },
                        ),
                    ))
                });
        let shapes = row().children(SHAPES.iter().copied().enumerate().map(
            |(i, (shape, title))| {
                row()
                    .id(("formula-shape", i))
                    .debug_selector(move || title.into())
                    .flex_col()
                    .flex_1()
                    .gap_1()
                    .py_2()
                    .text_sm()
                    .rounded_md()
                    .cursor_pointer()
                    .when_else(
                        shape == draft.shape,
                        |v| v.bg(self.tint()).text_color(accent),
                        |v| v.hover(move |v| v.bg(hover)),
                    )
                    .child(
                        svg()
                            .path(format!("math/{i}"))
                            .w(px(90.))
                            .h(px(26.))
                            .text_color(if shape == draft.shape {
                                accent
                            } else {
                                self.icon_ink()
                            }),
                    )
                    .child(self.tr(title))
                    .on_click(cx.listener(move |app, _, w, cx| {
                        if let Some(draft) = &mut app.formula {
                            draft.shape = shape;
                            draft.focus(w, cx);
                            cx.notify();
                        }
                    }))
            },
        ));
        let field = |index: usize, width: f32| {
            div()
                .debug_selector(move || LABELS[index].into())
                .w(px(width))
                .child(
                    Input::new(&draft.inputs[index]).tab_index(
                        draft
                            .shape
                            .fields()
                            .iter()
                            .position(|i| *i == index)
                            .unwrap() as isize,
                    ),
                )
        };
        let structure = match draft.shape {
            Fraction => column()
                .gap_2()
                .child(field(0, 230.))
                .child(div().h(px(1.)).bg(self.icon_ink()))
                .child(field(1, 230.)),
            Root => row()
                .gap_0()
                .child(div().text_size(px(48.)).child("√"))
                .child(
                    div()
                        .border_t_1()
                        .border_color(self.icon_ink())
                        .pt_1()
                        .child(field(0, 230.)),
                ),
            Power | Index => {
                let up = draft.shape == Power;
                row()
                    .gap_1()
                    .child(
                        div()
                            .when_else(up, |v| v.mt_8(), |v| v.mb_8())
                            .child(field(0, 190.)),
                    )
                    .child(
                        div()
                            .when_else(up, |v| v.mb_8(), |v| v.mt_8())
                            .child(field(if up { 2 } else { 3 }, 108.)),
                    )
            }
            Sum | Integral => {
                let integral = draft.shape == Integral;
                row()
                    .gap_3()
                    .child(
                        column()
                            .items_center()
                            .gap_1()
                            .child(field(5, 112.))
                            .child(div().text_size(px(34.)).child(if integral {
                                "∫"
                            } else {
                                "∑"
                            }))
                            .child(field(4, 112.)),
                    )
                    .child(field(0, 200.))
                    .when(integral, |v| {
                        v.child(div().text_size(px(21.)).child("d"))
                            .child(field(6, 94.))
                    })
            }
        };
        let source = draft.source(cx);
        let ready = draft.missing(cx).is_none();
        column()
            .p_4()
            .gap_3()
            .tab_group()
            .child(top)
            .child(shapes)
            .child(
                row()
                    .h(px(156.))
                    .justify_center()
                    .rounded_lg()
                    .bg(self.well())
                    .child(structure),
            )
            .child(
                row()
                    .gap_3()
                    .child(div().text_sm().text_color(self.muted_ink()).child(
                        if draft.format == Format::Typst {
                            "Typst"
                        } else {
                            "LaTeX"
                        },
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_family(if self.settings.editor.is_empty() {
                                gpui_component::Theme::global(cx).mono_font_family.clone()
                            } else {
                                self.settings.editor.clone().into()
                            })
                            .child(source),
                    ),
            )
            .child(
                row()
                    .child(
                        div()
                            .text_sm()
                            .text_color(self.muted_ink())
                            .child(self.tr("Tab 切换输入框，Enter 确认，Esc 取消")),
                    )
                    .child(spacer())
                    .child(
                        self.button(
                            "formula-apply",
                            if draft.range.is_empty() {
                                "插入公式"
                            } else {
                                "替换选区"
                            },
                            Command::ApplyFormula,
                            ready,
                            cx,
                        )
                        .debug_selector(|| "formula-apply".into())
                        .when(!ready, |v| v.opacity(0.55)),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::{Command, Format, Workspace, LABELS, SHAPES};
    use gpui::{px, size, AppContext, Entity, TestAppContext, VisualTestContext};
    use gpui_component::Root as WindowRoot;

    #[test]
    fn common_structures_generate_native_math() {
        let values = ["x+1", "y", "2", "i", "1", "n", "x"];
        let tex = [
            r"\frac{x+1}{y}",
            r"\sqrt{x+1}",
            "{x+1}^{2}",
            "{x+1}_{i}",
            r"\sum_{1}^{n} x+1",
            r"\int_{1}^{n} x+1\,dx",
        ];
        let mut document = String::new();
        for ((shape, _), expected) in SHAPES.into_iter().zip(tex) {
            for format in [Format::Latex, Format::Typst, Format::Markdown] {
                let source = shape.source(format, &values);
                let recovered = shape.unpack(format, &source).unwrap();
                for i in shape.fields() {
                    assert_eq!(recovered[*i], values[*i]);
                }
            }
            assert_eq!(shape.source(Format::Latex, &values), expected);
            assert_eq!(shape.source(Format::Markdown, &values), expected);
            document.push_str(&format!("$ {} $\n\n", shape.source(Format::Typst, &values)));
        }
        let dir = tempfile::tempdir().unwrap();
        crate::typeset::typeset(document, dir.path()).unwrap();
    }

    fn setup<'a>(
        cx: &'a mut TestAppContext,
        format: Format,
        text: &str,
    ) -> (Entity<Workspace>, &'a mut VisualTestContext) {
        cx.update(gpui_component::init);
        cx.update(crate::bind_workspace_keys);
        let mut view = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let app = cx.new(|cx| {
                let mut app = Workspace::new(w, cx);
                app.load(None, format, text.into(), w, cx);
                app
            });
            view = Some(app.clone());
            WindowRoot::new(app, w, cx)
        });
        cx.simulate_resize(size(px(940.), px(580.)));
        (view.unwrap(), cx)
    }

    fn click(cx: &mut VisualTestContext, name: &'static str) {
        cx.run_until_parked();
        let bounds = cx
            .debug_bounds(name)
            .unwrap_or_else(|| panic!("missing {name}"));
        cx.simulate_click(bounds.center(), Default::default());
        cx.run_until_parked();
    }

    #[gpui::test]
    fn selection_and_fraction_are_committed_as_one_undo_step(cx: &mut TestAppContext) {
        let (view, cx) = setup(cx, Format::Latex, "中文 $x+y$。");
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                let start = "中文 $".len();
                app.editor
                    .update(cx, |e, cx| e.select_bytes(start..start + 3, w, cx));
                app.handle(Command::Math, w, cx);
            })
        });
        click(cx, "visual-math");
        let top = cx.debug_bounds("表达式").unwrap();
        let bottom = cx.debug_bounds("分母").unwrap();
        assert!(top.bottom() < bottom.top());
        assert_eq!(top.left(), bottom.left());
        cx.simulate_input("2");
        cx.run_until_parked();
        cx.update(|_, cx| {
            let app = view.read(cx);
            assert_eq!(app.editor.read(cx).value().as_str(), "中文 $x+y$。");
            assert_eq!(app.formula.as_ref().unwrap().source(cx), r"\frac{x+y}{2}");
        });
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        cx.update(|_, cx| {
            let app = view.read(cx);
            assert!(!app.popup_open() && app.formula.is_none());
            assert_eq!(
                app.editor.read(cx).value().as_str(),
                r"中文 $\frac{x+y}{2}$。"
            );
        });
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-z"
        } else {
            "ctrl-z"
        });
        cx.run_until_parked();
        cx.update(|_, cx| {
            assert_eq!(
                view.read(cx).editor.read(cx).value().as_str(),
                "中文 $x+y$。"
            )
        });
    }

    #[gpui::test]
    fn tab_cancel_and_display_insertion(cx: &mut TestAppContext) {
        let (view, cx) = setup(cx, Format::Markdown, "");
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.settings.english = true;
                app.handle(Command::VisualMath, w, cx);
            })
        });
        cx.run_until_parked();
        cx.simulate_input("x");
        cx.simulate_keystrokes("tab");
        cx.simulate_input("y");
        cx.run_until_parked();
        cx.update(|_, cx| {
            assert_eq!(
                view.read(cx).formula.as_ref().unwrap().source(cx),
                r"$\frac{x}{y}$"
            )
        });
        for (shape, key) in SHAPES {
            let bounds = cx.debug_bounds(key).unwrap();
            cx.simulate_click(bounds.center(), Default::default());
            cx.run_until_parked();
            let panel = cx.debug_bounds("toolbar-popup").unwrap();
            assert!(panel.bottom() < px(580.));
            for index in shape.fields() {
                let input = cx.debug_bounds(LABELS[*index]).unwrap();
                assert!(input.left() >= panel.left() && input.right() <= panel.right());
                assert!(input.top() > bounds.bottom() && input.bottom() <= panel.bottom());
            }
        }
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                assert!(!app.popup_open() && app.formula.is_none());
                assert!(app.editor.read(cx).value().is_empty());
                app.handle(Command::VisualMath, w, cx);
            })
        });
        click(cx, "根式");
        click(cx, "formula-mode-1");
        cx.simulate_input("x");
        click(cx, "formula-apply");
        cx.update(|_, cx| {
            assert_eq!(
                view.read(cx).editor.read(cx).value().as_str(),
                "$$\n\\sqrt{x}\n$$"
            )
        });
    }
}
