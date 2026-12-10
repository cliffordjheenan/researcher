---
name: publish
description: Writing for readers, in any field, from a blog post to a journal article or dissertation chapter. Use when a result is going into a draft under papers/, or the user asks for a paper, abstract, chapter or submission to be written, revised or archived. Covers finding the venue's own rules, AI disclosure, structure, the paper's files, the PDF, and archiving with a DOI.
---

# Publish

The user decides what the work claims. Claude drafts and structures where the
destination allows it, and does not invent citations or submit anything.

## First: whose rules

Read `CLAUDE.md` for where this is headed, then read that venue's own pages before
drafting. Do not rely on memory, or on a general guide, for any of this; it changes,
and it differs between journals and between programs:

- **AI policy.** Record the rule and its address in `sources/ai-policy.md`. It can bar
  AI-written text, require approval in advance, or restrict AI-made figures. If it bars
  AI-written text, the user writes the prose, and Claude critiques, checks and tests.
- **Author guide.** Structure, length, citation style, figure format, what data and
  code must be shared.
- **The field's conventions.** Read two or three recent papers from the venue and match
  their structure and register. Do not impose one field's shape on another: a philosophy
  paper has no Methods section, and a mathematics paper usually has no conclusions.

What held when these were last read (2026-11-02), as a starting point only:

- AI cannot be an author, because it cannot take responsibility; authors answer for
  everything submitted (ICMJE, section V.A). MLA also advises against treating the tool
  as an author.
- Disclosure at submission is widely required. Elsevier asks for a declaration before
  the references naming the tool and purpose, with AI used in the research itself
  described in Methods.
- Figures: Elsevier allows data visualizations only when derived directly from the data
  by reproducible methods, and bars creating or altering primary research images with
  AI. Some programs bar AI-made figures in a thesis outright. A figure built here reads
  its data from files, which supports the first case and does not settle the second.
- Dissertations vary most, down to the department: some bar AI-written text, some need
  the committee's written permission first. Check the program, and get permission in
  writing.

## The AI-use statement

The record makes this honest and easy. From `journals/`, git and `sources/`, draft what
was used and for what: the tool and model, what it did (searching, code, drafting,
figures), and that the author reviewed the result and takes responsibility. Give the user
the draft; the statement is theirs. Include it even where it is not required, unless the
venue says otherwise. Without a venue, a short note of how the work was made is still
honest.

## Writing

**Say what is established.** Before anything else, write in one or two sentences what new
fact, argument or reading the work establishes. If they cannot be written, it is not ready.

**Each scale stands alone.** Title and abstract carry the result for a one-minute reader.
Figures and captions carry it for five minutes. The introduction, each paragraph's first
sentence and the end carry it for ten. The body carries the whole argument. Check by
reading each layer alone.

**Outline before prose.** Write the whole story as first sentences and read them in order.
Each paragraph then stays on its first sentence. Expect to redraft early sections many
times; the introduction is often the last to settle.

**Say where each claim stands.** Assume an outside expert in the receiving field, with no
project shorthand.

| Don't | Use |
|---|---|
| emerges | follows from, or is |
| proves | shows, with its scope |
| matches | agrees to N places, or differs by |
| novel | to our knowledge, or omit |

Leave out "obviously," "clearly," "trivially," "remarkably," and vague accomplishment such
as "shed light on" or "pave the way." If the specific sentence cannot be written, the
conclusion is not worked out. A sentence that does not follow from the last says what it
follows from.

**Write what does not exist elsewhere.** The numbers with their parameters, the negative
results, the framing taken and dropped, where this parts from published work. Cite a source
where it is used instead of re-narrating it. Stop when the claim is made.

Mathematical and physical writing has its own conventions: `mathematical-writing.md`, beside
this file, when the work is that kind.

## The paper

A paper comes out as a paper, and looks good from its first build. Use what the field or journal uses: its
LaTeX class, Word or Typst where those are expected. With no venue yet, in physics and mathematics, start from
REVTeX's `reprint` (`\documentclass[aps,pra,reprint,superscriptaddress,nofootinbib]{revtex4-2}`), as the example
does; elsewhere, the class of a leading journal in the field. The `macmillan` skill sets a paper as an 1870s book,
only when the user asks for it. Keep a paper in `papers/<name>/` with:

- its source, and its built `paper.pdf`
- each figure's script, its data, and the figure it makes
- `paper.json`: `{ "title": "...", "authors": ["..."], "abstract": "..." }`

Nothing interactive goes inside the paper. The paper points to the code and runs behind each claim at a fixed commit
(the study's `.claude/rules/paper.md`, "Lean: the paper points, the code carries").

## Dates and revisions

A paper's dateline is the date of its public release; before that it says "draft". A revision note belongs only to a
version after a public release, where a reader could have seen the earlier one (Zenodo then records it as a new
version). What changed before the first release -- numbers corrected, wording scoped -- is the study's history, kept
in its journals, `claims.md` and git, not in the paper: the paper simply states the corrected result.

## A paper's figures

A paper's figure is made for the page, from the data, by a script kept beside it. It is never a screenshot.

- **Decide the width first and build at it** (3.375 in for a REVTeX column, 7 in across two), then never scale it, so
  the type stays its size. Vector PDF. Type 6 pt or larger.
- **Say what it shows on the figure.** Axes with their units, panels `(a)`, `(b)`, a colour bar with a labelled zero. Label
  a line beside the line where it fits. The caption says what was computed, with what parameters, and describes each panel.
- **Colour carries meaning.** Dark blue `#1f4e79`, orange `#e0a45e`, grey `#8a8a8a` for separate things; blue through
  near-white to rust (`#1f4e79`, `#7fa8c9`, `#f2f2f2`, `#eec89a`, `#a34a1d`) for a signed quantity, its scale symmetric
  about zero and shared across panels. No red-green pair. Lines also differ by dash, so they survive greyscale print.
- **Keep the marks that carry the result.** Thin frame (0.6 pt), no top or right spine on a plot, no grid unless it is read from.
- **Look at it,** on the built page and not only alone: labels hitting lines are the usual fault.

In matplotlib, which is installed on demand, start with this. In R or another tool, set the same values:

```python
matplotlib.rcParams.update({
    "font.family": "sans-serif", "font.sans-serif": ["Arial", "Helvetica", "DejaVu Sans"],
    "font.size": 7, "axes.labelsize": 7, "xtick.labelsize": 6.5, "ytick.labelsize": 6.5,
    "axes.linewidth": 0.6, "xtick.major.width": 0.6, "ytick.major.width": 0.6,
    "pdf.fonttype": 42,  # keeps the type as text in the PDF
})
```

## The PDF

Build with what the source needs, such as `tectonic -X compile paper.tex`, and keep the result as `paper.pdf`. If the
tool is not installed, say which and why, and get the user's agreement first. Then read the PDF yourself: every
reference, figure and equation.

## Sharing the study

What is shared is the study's repository at the commit the paper cites: its code, its runs, its `claims.md`.
The public repository starts fresh, without the study's private history, so its commits are not the study's. A
paper cites the public repository and its release tag (and the release's archived DOI, below), never a commit of
the private study. Only
what the reader should see goes in it: no `data/private/`, no `sources/` PDFs. Before it goes out, ask whose material
it was made from and what its licence allows, and say so in the paper.

## Archiving

A repository can move or go offline, so the record is an archived copy with a DOI, and the paper cites it.
Zenodo's GitHub integration archives each release of a public repository and gives it a DOI.
Add `CITATION.cff` (GitHub and Zenodo read it for the citation) and a license, and say which parts
of the project it covers. Publishing, pushing and submitting are the user's word.

## The people whose work it builds on

A paper that sits inside someone's active programme -- extends their framework, answers a question they named, or
corrects their numbers -- is not published as a surprise to them. Before it goes up:

- **Notice, not a review request.** A short note to each such author, from the user's own address: the paper (or the
  study's link), one sentence on what it finds, one on how it builds on their work, the AI use stated in the first
  lines with the disclosure linked, and the date it will be posted -- two or three weeks out. If it overlaps with work
  in progress in their group, or they see an error, the user wants to know before then, to cite them or hold it.
  Silence means it goes ahead on that date; they are not asked to referee.
- **Short and checkable.** Six or seven sentences. One result with its number; the one command that reproduces it.
  No "breakthrough", nothing claimed beyond what the paper shows.
- **One paper, the most checkable.** Not a bundle.
- **What a reply asks, done.** Work in progress cited or waited for; an error fixed in a new version, the fix said in
  the revision note; an objection answered in the paper or the paper held. What was sent, when, and any reply are kept
  in `sources/correspondence/`, the author's private notes, never published.
- **An open problem they named is not mentioned** until the study has a result on it; mentioning it earlier reads as a
  promise.

Claude drafts the note; the user edits and sends it.

## Before it goes out

1. Say the one or two sentences aloud. Read the abstract alone, then each caption alone, then
   each paragraph's first sentence in order.
2. Open every reference and check that it says what it is cited for.
3. Run the `attack` skill on anything not yet attacked.
4. Recommend the user get someone who can check the work to read it (`ADVISORY.md`).
5. The notes to the people whose work it builds on sent, and their date passed (above).
