<p align="center">
  <img src="packaging/aurora-tex.svg" width="84" alt="">
</p>
<h1 align="center">AuroraTex</h1>
<p align="center">
  <strong>A native desktop editor for Markdown, Typst, and LaTeX</strong><br>
  Built in Rust with GPUI, AuroraTex renders its interface without a WebView.
</p>
<p align="center">
  <a href="README.md">简体中文</a> · <strong>English</strong>　│　<a href="https://github.com/theonegis/Aurora-Tex/releases/latest"><strong>Download AuroraTex</strong></a> · <a href="https://github.com/theonegis/Aurora-Tex/releases">Release notes</a>
</p>

![AuroraTex showing a document outline, Typst source, and a PDF preview with a line chart and an equation](docs/screenshots/workspace-en.png)

## From notes to papers

Write beside a preview of the finished page. Double-click a passage in the preview to jump back to its source.

- **[Markdown](examples/note.md)** — Preview as you type and export an A4 PDF.
- **[Typst](examples/paper.typ)** — The built-in compiler typesets your work as you write. Preview and export PDFs offline.
- **[LaTeX](examples/paper.tex)** — Choose from 15 journal and conference templates. Compile with XeLaTeX, LuaLaTeX, or pdfLaTeX and preview the PDF. [Template guide (中文)](docs/publisher-templates.md)

## Review AI edits sentence by sentence

Enable **AI writing** in Settings. Connect to Ollama or LM Studio locally, or use a remote OpenAI-compatible API. Each profile keeps its own API key and model, so you can switch services while writing.

Select a passage, press **Ctrl+Shift+I** (**⌘⇧I** on macOS) to open the panel, then click **Send selection**. Compare drafts inline or side by side. **Accept one edit and reject another in the same sentence.** Preview the final draft, then apply your choices in one step.

## Insert visually, edit the source

Fill in a fraction, pick a table size, insert an image, or enter a DOI to create a `.bib` entry and cite it. In LaTeX and Typst, you can also choose paragraph alignment, numbering, and bullet styles. **The generated source stays editable.**

| Side-by-side review | Insert & format |
| :---: | :---: |
| <img src="docs/screenshots/review-en.png" width="480" alt="Original text and suggested wording with individual changes highlighted and controls to accept or reject them"> | <img src="docs/screenshots/insert-en.png" width="480" alt="Visual controls for tables, equations, images, citations, paragraph alignment, and lists"> |

## Install

[Download the latest release](https://github.com/theonegis/Aurora-Tex/releases/latest) · macOS Apple Silicon (DMG) · Windows x64 (EXE) · Linux x64 (DEB / RPM)

Markdown and the built-in Typst compiler work out of the box. LaTeX requires TeX Live, MacTeX, or MiKTeX. PDF previews for LaTeX and an external Typst compiler also require Poppler.

<details>
<summary>Run from source</summary>

Install stable Rust and the [build dependencies](.github/workflows/release.yml) for your platform. Run these commands from the repository root.

```sh
cargo run --locked -- examples/paper.typ
cargo test --locked
```

See [scripts](scripts) for platform packaging tools.

</details>

---

[Noncommercial license](LICENSE) · [Commercial licensing](COMMERCIAL-LICENSE.md) · [Third-party notices](docs/NOTICES.md)
