use crate::Format;

// Display / plain Markdown, LaTeX math body, Typst math body.
pub const ITEMS: &[(&str, &str, &str)] = &[
    ("a⁄b", r"\frac{a}{b}", "frac(a,b)"),
    ("√x", r"\sqrt{x}", "sqrt(x)"),
    ("x²", "x^{2}", "x^2"),
    ("xᵢ", "x_{i}", "x_i"),
    ("∑ᵢ₌₁ⁿ xᵢ", r"\sum_{i=1}^{n} x_i", "sum_(i=1)^n x_i"),
    (
        "∫ₐᵇ f(x) dx",
        r"\int_a^b f(x)\,dx",
        "integral_a^b f(x) dif x",
    ),
    ("lim x→∞", r"\lim_{x\to\infty} f(x)", "lim_(x -> oo) f(x)"),
    (
        "∂f/∂x",
        r"\frac{\partial f}{\partial x}",
        "frac(partial f,partial x)",
    ),
    ("πr²", r"\pi r^2", "pi r^2"),
    ("a² + b² = c²", "a^2+b^2=c^2", "a^2+b^2=c^2"),
    ("α", r"\alpha", "alpha"),
    ("β", r"\beta", "beta"),
    ("γ", r"\gamma", "gamma"),
    ("δ", r"\delta", "delta"),
    ("Δ", r"\Delta", "Delta"),
    ("θ", r"\theta", "theta"),
    ("λ", r"\lambda", "lambda"),
    ("μ", r"\mu", "mu"),
    ("π", r"\pi", "pi"),
    ("ρ", r"\rho", "rho"),
    ("σ", r"\sigma", "sigma"),
    ("φ", r"\phi", "phi"),
    ("ω", r"\omega", "omega"),
    ("±", r"\pm", "plus.minus"),
    ("×", r"\times", "times"),
    ("÷", r"\div", "div"),
    ("≤", r"\leq", "<="),
    ("≥", r"\geq", ">="),
    ("≠", r"\neq", "!="),
    ("≈", r"\approx", "approx"),
    ("∞", r"\infty", "oo"),
    ("∈", r"\in", "in"),
    ("→", r"\to", "->"),
    ("⇒", r"\Rightarrow", "=>"),
];
pub fn snippet(index: usize, format: Format, before: &str) -> String {
    let (plain, latex, typst) = ITEMS[index];
    if format == Format::Markdown {
        return plain.into();
    }
    let body = if format == Format::Latex {
        latex
    } else {
        typst
    };
    let mut math = false;
    let mut escaped = false;
    let mut chars = before.chars().peekable();
    while let Some(ch) = chars.next() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '$' {
            if chars.peek() == Some(&'$') {
                chars.next();
            }
            math = !math;
        }
    }
    if math {
        format!(" {body} ")
    } else {
        format!("${body}$")
    }
}

#[test]
fn formulas() {
    use gpui::AssetSource;
    for (i, (_, latex, _)) in ITEMS.iter().enumerate() {
        let preview = crate::icons::Assets
            .load(&format!("math/{i}"))
            .unwrap()
            .unwrap();
        assert!(
            std::str::from_utf8(&preview)
                .unwrap()
                .contains(&format!("<title>{latex}</title>")),
            "Run scripts/render-math.py to refresh formula {i}"
        );
    }
    let src = (0..ITEMS.len())
        .map(|i| snippet(i, Format::Typst, ""))
        .collect::<Vec<_>>()
        .join("\n\n");
    let dir = tempfile::tempdir().unwrap();
    crate::typeset::typeset(src, dir.path()).unwrap();
    assert_eq!(snippet(0, Format::Latex, "$"), r" \frac{a}{b} ");
}
