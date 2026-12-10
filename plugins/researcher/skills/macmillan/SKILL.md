---
name: macmillan
description: Set a paper as a Macmillan mathematical book of the 1870s, after W. K. Clifford's Elements of Dynamic (1878) -- Old Standard type, a crown octavo page on cream paper, engraved-looking line figures, Byrne's four inks for colour. Use only when the user asks for this style by name, or for an old book or Victorian look. Not the default, and not for a journal submission, where the journal's class governs.
---

# The Macmillan style

A setting measured from scans of the books: every quantity in `macmillan-1870s.md`, with how it was
obtained and what stayed open. It is meant for a paper printed or read as an object. It is a
reconstruction: the trim and margins could not be measured (every scan is cropped inside the leaf), and the
typeface is a modern revival chosen by measurement. Say so if the user is going to describe it to anyone.

The scans themselves are not here. The spec's `library/` paths are where they were filed in the project that
measured them; the books are public domain and on the Internet Archive.

## Setting a paper

Copy `clifford.sty`, `paper-ground.jpg` and `paper-grain.png` beside the paper's source, then:

```latex
\documentclass[10pt]{article}
\usepackage{clifford}          % or [plain], for no paper texture
\setrunninghead{THE SHORT TITLE}
```

Build with `tectonic -X compile paper.tex` (it needs XeTeX, for the type). Do not load `amssymb`.

What the package gives:

- `\maketitle` as a chapter opening; `\section` as a centred heading in letterspaced caps, numbered `S 1.`.
- `cliffordwrap[0.34]` for a figure set right with text wrapping (issue it at the start of a paragraph with enough text after
  it to wrap), `cliffordfigure` at the full measure, `cliffordplate` on a page of its own, `cliffordtable` likewise. Each prints
  `Fig. 1.` or `Table 1.` centred above; `\caption{...}` inside takes the text only.
- Ink and paper at the measured colours, and `cliffred`, `cliffyellow`, `cliffblue`, `cliffblack`: the inks of Byrne's *Euclid* (1847).

`make-paper.py` regenerates the two paper images, if a different sheet is ever wanted.

## Figures

The Rust crate in `engrave/` writes TikZ from the same measurements: three stroke weights (ordinary, dashed at the measured
duty cycle, emphasis at 1.7), labels in the document's own italic, and the measured wander of a hand-cut line, the same each
time for a given figure. Colour is flat opaque fills that never overprint, with no continuous scale: a signed field is red where
positive, blue where negative, paper where it is below a floor (`Grid::sign_regions`).

Copy the folder out of `.claude/` first, so its build stays out of it, and write the figure's own example from the three there:

```
cp -R .claude/skills/macmillan/engrave tools/engrave
cargo run --release -q --manifest-path tools/engrave/Cargo.toml --example two_body > papers/<name>/figures/orbit.tex
```

`two_body` draws an orbit, `four_steps` a construction, `guidance_signs` a signed field from a CSV. Rust is installed on
demand, as any language is. Then `\input{figures/orbit.tex}` inside a figure environment. The numbers in an engraved figure
must come from the project's own computation, as in any paper, and its wander stays small enough not to misstate them.
