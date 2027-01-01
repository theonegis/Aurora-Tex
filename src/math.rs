use crate::Format;

pub mod visual;

// Plain Markdown, LaTeX math body, Typst math body.
pub type Formula = (&'static str, &'static str, &'static str);
pub struct Section {
    pub title: &'static str,
    pub columns: usize,
    pub items: &'static [Formula],
}

#[rustfmt::skip]
pub const CATEGORIES: &[(&str, &[Section])] = &[
    ("常用", &[
        Section { title: "常用公式", columns: 5, items: &[
            ("a⁄b", r"\frac{a}{b}", r"frac(a,b)"),
            ("√x", r"\sqrt{x}", r"sqrt(x)"),
            ("x²", r"x^{2}", r"x^2"),
            ("xᵢ", r"x_{i}", r"x_i"),
            ("∑ᵢ₌₁ⁿ xᵢ", r"\sum_{i=1}^{n} x_i", r"sum_(i=1)^n x_i"),
            ("∫ₐᵇ f(x) dx", r"\int_a^b f(x)\,dx", r"integral_a^b f(x) dif x"),
            ("lim x→∞", r"\lim_{x\to\infty} f(x)", r"lim_(x -> oo) f(x)"),
            ("∂f/∂x", r"\frac{\partial f}{\partial x}", r"frac(partial f,partial x)"),
            ("πr²", r"\pi r^2", r"pi r^2"),
            ("a² + b² = c²", r"a^2+b^2=c^2", r"a^2+b^2=c^2"),
        ]},
        Section { title: "运算与关系", columns: 12, items: &[
            ("±", r"\pm", r"plus.minus"),
            ("∓", r"\mp", r"minus.plus"),
            ("×", r"\times", r"times"),
            ("÷", r"\div", r"div"),
            ("·", r"\cdot", r"dot.op"),
            ("∘", r"\circ", r"compose"),
            ("=", r"=", r"="),
            ("≠", r"\neq", r"!="),
            ("≈", r"\approx", r"approx"),
            ("≡", r"\equiv", r"equiv"),
            ("≤", r"\leq", r"<="),
            ("≥", r"\geq", r">="),
            ("∞", r"\infty", r"oo"),
            ("∝", r"\propto", r"prop"),
            ("→", r"\to", r"->"),
            ("⇒", r"\Rightarrow", r"=>"),
            ("⇔", r"\Leftrightarrow", r"<=>"),
            ("∀", r"\forall", r"forall"),
            ("∃", r"\exists", r"exists"),
            ("∧", r"\land", r"and"),
            ("∨", r"\lor", r"or"),
            ("¬", r"\neg", r"not"),
            ("…", r"\ldots", r"dots.h"),
            ("⋯", r"\cdots", r"dots.c"),
        ]},
        Section { title: "集合", columns: 12, items: &[
            ("∈", r"\in", r"in"),
            ("∉", r"\notin", r"in.not"),
            ("⊂", r"\subset", r"subset"),
            ("⊆", r"\subseteq", r"subset.eq"),
            ("⊇", r"\supseteq", r"supset.eq"),
            ("∪", r"\cup", r"union"),
            ("∩", r"\cap", r"inter"),
            ("∅", r"\emptyset", r"emptyset"),
            ("∖", r"\setminus", r"without"),
            ("ℝ", r"\mathbf{R}", r"RR"),
            ("ℤ", r"\mathbf{Z}", r"ZZ"),
            ("ℕ", r"\mathbf{N}", r"NN"),
        ]},
    ]),
    ("希腊字母", &[
        Section { title: "小写", columns: 12, items: &[
            ("α", r"\alpha", r"alpha"),
            ("β", r"\beta", r"beta"),
            ("γ", r"\gamma", r"gamma"),
            ("δ", r"\delta", r"delta"),
            ("ε", r"\varepsilon", r"epsilon"),
            ("ζ", r"\zeta", r"zeta"),
            ("η", r"\eta", r"eta"),
            ("θ", r"\theta", r"theta"),
            ("ι", r"\iota", r"iota"),
            ("κ", r"\kappa", r"kappa"),
            ("λ", r"\lambda", r"lambda"),
            ("μ", r"\mu", r"mu"),
            ("ν", r"\nu", r"nu"),
            ("ξ", r"\xi", r"xi"),
            ("ο", r"o", r"omicron"),
            ("π", r"\pi", r"pi"),
            ("ρ", r"\rho", r"rho"),
            ("σ", r"\sigma", r"sigma"),
            ("τ", r"\tau", r"tau"),
            ("υ", r"\upsilon", r"upsilon"),
            ("φ", r"\varphi", r"phi"),
            ("χ", r"\chi", r"chi"),
            ("ψ", r"\psi", r"psi"),
            ("ω", r"\omega", r"omega"),
        ]},
        Section { title: "大写", columns: 12, items: &[
            ("Α", r"\mathrm{A}", r"Alpha"),
            ("Β", r"\mathrm{B}", r"Beta"),
            ("Γ", r"\Gamma", r"Gamma"),
            ("Δ", r"\Delta", r"Delta"),
            ("Ε", r"\mathrm{E}", r"Epsilon"),
            ("Ζ", r"\mathrm{Z}", r"Zeta"),
            ("Η", r"\mathrm{H}", r"Eta"),
            ("Θ", r"\Theta", r"Theta"),
            ("Ι", r"\mathrm{I}", r"Iota"),
            ("Κ", r"\mathrm{K}", r"Kappa"),
            ("Λ", r"\Lambda", r"Lambda"),
            ("Μ", r"\mathrm{M}", r"Mu"),
            ("Ν", r"\mathrm{N}", r"Nu"),
            ("Ξ", r"\Xi", r"Xi"),
            ("Ο", r"\mathrm{O}", r"Omicron"),
            ("Π", r"\Pi", r"Pi"),
            ("Ρ", r"\mathrm{P}", r"Rho"),
            ("Σ", r"\Sigma", r"Sigma"),
            ("Τ", r"\mathrm{T}", r"Tau"),
            ("Υ", r"\Upsilon", r"Upsilon"),
            ("Φ", r"\Phi", r"Phi"),
            ("Χ", r"\mathrm{X}", r"Chi"),
            ("Ψ", r"\Psi", r"Psi"),
            ("Ω", r"\Omega", r"Omega"),
        ]},
    ]),
    ("高等数学", &[
        Section { title: "极限与微分", columns: 5, items: &[
            ("lim x→0 f(x)", r"\lim_{x\to0}f(x)", r"lim_(x -> 0) f(x)"),
            ("Δx", r"\Delta x", r"Delta x"),
            ("dy/dx", r"\frac{dy}{dx}", r"frac(dif y,dif x)"),
            ("d²y/dx²", r"\frac{d^2y}{dx^2}", r"frac(dif^2 y,dif x^2)"),
            ("f′(x)", r"f'(x)", r"f'(x)"),
            ("∂", r"\partial", r"partial"),
            ("∂²f/∂x∂y", r"\frac{\partial^2 f}{\partial x\partial y}", r"frac(partial^2 f,partial x partial y)"),
            ("∇f", r"\nabla f", r"nabla f"),
            ("∇²f", r"\nabla^2 f", r"nabla^2 f"),
            ("d²f", r"d^2f", r"dif^2 f"),
        ]},
        Section { title: "积分与级数", columns: 5, items: &[
            ("∫f(x)dx", r"\int f(x)\,dx", r"integral f(x) dif x"),
            ("∫ₐᵇ f(x) dx", r"\int_a^b f(x)\,dx", r"integral_a^b f(x) dif x"),
            ("∬ᴅ f dA", r"\int\!\!\int_D f\,dA", r"integral.double_D f dif A"),
            ("∭ᵥ f dV", r"\int\!\!\int\!\!\int_V f\,dV", r"integral.triple_V f dif V"),
            ("∮ f ds", r"\oint_C f\,ds", r"integral.cont_C f dif s"),
            ("∑ₙ₌₁∞ aₙ", r"\sum_{n=1}^{\infty}a_n", r"sum_(n=1)^oo a_n"),
            ("∏ᵢ₌₁ⁿ xᵢ", r"\prod_{i=1}^n x_i", r"product_(i=1)^n x_i"),
            ("n!", r"n!", r"n!"),
            ("eˣ", r"e^x", r"e^x"),
            ("ln x", r"\ln x", r"ln x"),
        ]},
        Section { title: "多行公式", columns: 3, items: &[
            ("⎧ x + y = 1  \n⎩ x − y = 0", r"\left\{\begin{array}{l}x+y=1\\x-y=0\end{array}\right.", r"cases(x+y=1,x-y=0)"),
            ("x + y = 1  \nx − y = 0", r"\begin{array}{rcl}x+y&=&1\\x-y&=&0\end{array}", r"x+y &= 1 \ x-y &= 0"),
            ("f(x) = ⎧ x², x ≥ 0  \n       ⎩ −x, x < 0", r"f(x)=\left\{\begin{array}{ll}x^2,&x\geq0\\-x,&x<0\end{array}\right.", r"f(x)=cases(x^2 & x>=0, -x & x<0)"),
        ]},
    ]),
    ("线性代数", &[
        Section { title: "矩阵与行列式", columns: 4, items: &[
            ("⎛a b⎞  \n⎝c d⎠", r"\left(\begin{array}{cc}a&b\\c&d\end{array}\right)", r"mat(a,b;c,d)"),
            ("⎡a b⎤  \n⎣c d⎦", r"\left[\begin{array}{cc}a&b\\c&d\end{array}\right]", r"lr([ mat(delim: #none, a,b;c,d) ])"),
            ("│a b│  \n│c d│", r"\left|\begin{array}{cc}a&b\\c&d\end{array}\right|", r"lr(| mat(delim: #none, a,b;c,d) |)"),
            ("⎛a b c⎞  \n⎜d e f⎟  \n⎝g h i⎠", r"\left(\begin{array}{ccc}a&b&c\\d&e&f\\g&h&i\end{array}\right)", r"mat(a,b,c;d,e,f;g,h,i)"),
            ("⎛x⎞  \n⎜y⎟  \n⎝z⎠", r"\left(\begin{array}{c}x\\y\\z\end{array}\right)", r"vec(x,y,z)"),
            ("⎛1 0 0⎞  \n⎜0 1 0⎟  \n⎝0 0 1⎠", r"\left(\begin{array}{ccc}1&0&0\\0&1&0\\0&0&1\end{array}\right)", r"mat(1,0,0;0,1,0;0,0,1)"),
            ("│a b c│  \n│d e f│  \n│g h i│", r"\left|\begin{array}{ccc}a&b&c\\d&e&f\\g&h&i\end{array}\right|", r"lr(| mat(delim: #none, a,b,c;d,e,f;g,h,i) |)"),
            ("⎧ ax + by = u  \n⎩ cx + dy = v", r"\left\{\begin{array}{l}ax+by=u\\cx+dy=v\end{array}\right.", r"cases(a x+b y=u,c x+d y=v)"),
        ]},
        Section { title: "向量与矩阵运算", columns: 5, items: &[
            ("x⃗", r"\vec{x}", r"arrow(x)"),
            ("u·v", r"u\cdot v", r"u dot.op v"),
            ("u×v", r"u\times v", r"u times v"),
            ("⟨u,v⟩", r"\langle u,v\rangle", r"⟨u,v⟩"),
            ("‖x‖", r"\|x\|", r"norm(x)"),
            ("Aᵀ", r"A^{\mathrm{T}}", r"A^T"),
            ("A⁻¹", r"A^{-1}", r"A^(-1)"),
            ("det A", r"\det A", r"det A"),
            ("rank A", r"\mathrm{rank}\,A", r"upright(r a n k) A"),
            ("Ax = λx", r"Ax=\lambda x", r"A x = lambda x"),
        ]},
    ]),
    ("概率统计", &[
        Section { title: "概率与分布", columns: 5, items: &[
            ("P(A)", r"P(A)", r"P(A)"),
            ("P(A│B)", r"P(A\mid B)", r"P(A bar.v B)"),
            ("P(A∩B)", r"P(A\cap B)", r"P(A inter B)"),
            ("P(A∪B)", r"P(A\cup B)", r"P(A union B)"),
            ("Aᶜ", r"A^c", r"A^c"),
            ("C(n,k)", r"{n\choose k}", r"binom(n,k)"),
            ("X ∼ N(μ,σ²)", r"X\sim N(\mu,\sigma^2)", r"X tilde.op N(mu,sigma^2)"),
            ("F(x)", r"F(x)", r"F(x)"),
            ("f(x)", r"f(x)", r"f(x)"),
            ("χ²", r"\chi^2", r"chi^2"),
        ]},
        Section { title: "期望、方差与抽样", columns: 5, items: &[
            ("E(X)", r"E(X)", r"E(X)"),
            ("Var(X)", r"\mathrm{Var}(X)", r"upright(V a r)(X)"),
            ("Cov(X,Y)", r"\mathrm{Cov}(X,Y)", r"upright(C o v)(X,Y)"),
            ("ρₓᵧ", r"\rho_{XY}", r"rho_(X Y)"),
            ("σ²", r"\sigma^2", r"sigma^2"),
            ("x̄", r"\bar{x}", r"macron(x)"),
            ("s²", r"s^2", r"s^2"),
            ("θ̂", r"\hat{\theta}", r"hat(theta)"),
            ("μ ± σ", r"\mu\pm\sigma", r"mu plus.minus sigma"),
            ("z = (x−μ)/σ", r"z=\frac{x-\mu}{\sigma}", r"z=frac(x-mu,sigma)"),
        ]},
    ]),
];

pub fn items() -> impl Iterator<Item = &'static Formula> {
    CATEGORIES
        .iter()
        .flat_map(|(_, sections)| sections.iter())
        .flat_map(|s| s.items)
}

pub fn snippet(index: usize, format: Format, before: &str) -> String {
    let (plain, latex, typst) = *items().nth(index).expect("formula index");
    if format == Format::Markdown {
        return plain.into();
    }
    let body = if format == Format::Latex {
        latex
    } else {
        typst
    };
    if in_formula(format, before) {
        format!(" {body} ")
    } else if latex.contains(r"\begin{array}") {
        if format == Format::Latex {
            format!(r"\[{body}\]")
        } else {
            format!("$ {body} $")
        }
    } else {
        format!("${body}$")
    }
}

fn in_formula(format: Format, before: &str) -> bool {
    let mut math = false;
    let mut chars = before.char_indices().peekable();
    while let Some((i, ch)) = chars.next() {
        match ch {
            '%' if format == Format::Latex => {
                chars.by_ref().find(|(_, c)| *c == '\n');
            }
            '\\' => {
                let next = chars.next().map(|(_, c)| c);
                if format != Format::Latex {
                    continue;
                }
                match next {
                    Some('[' | '(') => math = true,
                    Some(']' | ')') => math = false,
                    Some('b' | 'e') => {
                        let tail = &before[i..];
                        let env = tail
                            .strip_prefix(r"\begin{")
                            .or_else(|| tail.strip_prefix(r"\end{"));
                        if let Some((name, _)) = env.and_then(|s| s.split_once('}')) {
                            if matches!(
                                name.trim_end_matches('*'),
                                "equation"
                                    | "align"
                                    | "alignat"
                                    | "gather"
                                    | "multline"
                                    | "eqnarray"
                                    | "math"
                                    | "displaymath"
                            ) {
                                math = next == Some('b');
                            }
                        }
                    }
                    _ => {}
                }
            }
            '$' => {
                if matches!(chars.peek(), Some((_, '$'))) {
                    chars.next();
                }
                math = !math;
            }
            _ => {}
        }
    }
    math
}

#[test]
fn formulas() {
    use gpui::AssetSource;
    for (i, (_, latex, _)) in items().enumerate() {
        let preview = crate::icons::Assets
            .load(&format!("math/{i}"))
            .unwrap()
            .unwrap();
        assert!(
            std::str::from_utf8(&preview).unwrap().contains(&format!(
                "<title>{}</title>",
                latex
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;")
            )),
            "Run scripts/render-math.py to refresh formula {i}"
        );
    }
    let src = (0..items().count())
        .map(|i| snippet(i, Format::Typst, ""))
        .collect::<Vec<_>>()
        .join("\n\n");
    let dir = tempfile::tempdir().unwrap();
    crate::typeset::typeset(src, dir.path()).unwrap();
    assert_eq!(snippet(0, Format::Latex, "$"), r" \frac{a}{b} ");
}

#[test]
fn letters_and_arrays() {
    let greek = CATEGORIES[1].1;
    for (section, letters) in greek
        .iter()
        .zip(["αβγδεζηθικλμνξοπρστυφχψω", "ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩ"])
    {
        assert_eq!(section.items.len(), 24);
        assert_eq!(
            section.items.iter().map(|item| item.0).collect::<String>(),
            letters
        );
    }
    for (i, &(plain, latex, typst)) in items().enumerate() {
        assert_eq!(snippet(i, Format::Markdown, ""), plain);
        assert_eq!(snippet(i, Format::Latex, r"\[").trim(), latex);
        assert_eq!(snippet(i, Format::Typst, "$ ").trim(), typst);
        if latex.contains(r"\begin{array}") {
            assert_eq!(snippet(i, Format::Latex, r"\[x\]"), format!(r"\[{latex}\]"));
            assert_eq!(snippet(i, Format::Typst, ""), format!("$ {typst} $"));
        }
    }
}

#[test]
fn insertion_respects_math_environments_and_comments() {
    let inside = "% \\[ $\n\\begin{align*}\nx &= ";
    assert!(in_formula(Format::Latex, inside));
    assert!(!in_formula(
        Format::Latex,
        &format!(r"{inside}\end{{align*}}")
    ));
    assert!(!in_formula(Format::Latex, r"Cost \$1 % $"));
    assert!(in_formula(Format::Markdown, "$$\n"));
}
