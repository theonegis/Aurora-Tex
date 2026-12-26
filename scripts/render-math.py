"""Regenerate the offline formula palette with TeX Live's default Computer Modern."""
from html import escape
from pathlib import Path
import re
from subprocess import run
from tempfile import TemporaryDirectory

root = Path(__file__).resolve().parents[1]
items = (root / "src/math.rs").read_text().split("= &[", 1)[1].split("];", 1)[0]
formulas = re.findall(r'\(\s*"[^"]+",\s*r?"([^"]+)",\s*"[^"]+"', items)
if len(formulas) != len(re.findall(r"^    \(", items, re.MULTILINE)):
    raise ValueError("Check the formula list in src/math.rs")

dest = root / "assets/math"
dest.mkdir(exist_ok=True)
with TemporaryDirectory() as tmp:
    work = Path(tmp)
    # Each DVI page is a single expression. No fonts or TeX installation are needed at runtime.
    (work / "math.tex").write_text(
        r"\documentclass{article}\pagestyle{empty}\begin{document}" + "\n"
        + "".join(rf"\noindent ${expr}$\newpage" + "\n" for expr in formulas)
        + r"\end{document}" + "\n"
    )
    run(["latex", "-no-shell-escape", "-halt-on-error", "-interaction=nonstopmode",
         "math.tex"], cwd=work, check=True)
    run(["dvisvgm", "--no-fonts", "--exact-bbox", "--precision=3", "--page=1-",
         "--output=%p.svg", "math.dvi"], cwd=work, check=True)
    pages = sorted(work.glob("*.svg"), key=lambda file: int(file.stem))
    for i, (expr, page) in enumerate(zip(formulas, pages, strict=True)):
        svg = page.read_text()
        x, y, width, height = map(float, re.search(r"viewBox='([^']+)'", svg)[1].split())
        # Center all samples on the same em scale, preserving the formula aspect ratio.
        w, h = (112, 32) if i < 10 else (24, 24)
        scale = min(1.75 if i < 10 else 2, (w - 4) / width, (h - 4) / height)
        dx = (w - width * scale) / 2 - x * scale
        dy = (h - height * scale) / 2 - y * scale
        body = svg.split("<svg ", 1)[1].split(">", 1)[1].split("</svg>", 1)[0]
        (dest / f"{i}.svg").write_text(
            f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 {w} {h}">\n'
            f'<title>{escape(expr)}</title>\n'
            f'<g transform="translate({dx:.3f} {dy:.3f}) scale({scale:.4f})">{body}</g>\n</svg>\n'
        )
