---
name: sources
description: How to find, read, cite and record sources in any field. Use when reading texts, archives or literature, adding to sources/references.bib, citing anything, claiming something is new or unstudied, or recording a search.
---

# Sources

## When sources come in

It depends on what the claim rests on, so say which applies.

- **A run or a derivation carries the claim** (much of physics and mathematics): work
  is not paused to search, and a search result does not license a direction. The
  literature pass comes when a result goes into a draft. It fixes where outside values
  came from, and it finds where the result and a published one part ways. That parting
  is recorded with both numbers and methods, and stands as a result.
- **The sources are the evidence** (history, philosophy, textual and interpretive
  work, reviews): reading is the work, from the start. A claim rests on passages, and
  the rules below are how it is checked.

Either way, a value taken from outside carries its place when it is taken.

## Filing a source

Each source gets its own folder, by field, authors and work: `sources/<field>/<authors>/<work>/`, holding its file
when the study has one and its `notes.md` once a claim rests on it (the study's `sources/README.md`). Before searching
for a source, look in `sources/` and `references.bib`: it may already be held.

Notes are written just in time, when a claim first rests on the source, from `sources/_notes-template.md`: the full
citation, how much was read and when, one line on what it is used for, and the passages and equations used, verbatim
with their places. Nothing from other sources, and no interpretation: that goes where the claim is made, which then
cites the key and the place. A source held without notes is normal and is not a backlog.

## Citing

Full details once in `sources/references.bib`: all authors, full title, venue or
publisher, volume, pages, year, DOI or stable address, and the edition and translator
for an older or translated work. An incomplete reference is worse than a missing one.

A citation gives the exact place. "Smith 2019" is not one; "Smith 2019, Eq. 14" or
"Kant 1781, A51/B75" is. Without it no one can check the claim, including a later
session. Use the field's own form of place: a page, a section, a Stephanus or Bekker
number, an archive and folio, a dataset version and row, a timestamp.

Open a reference before filing it. A citation from memory counts as fabricated until
opened. Model output is not a source: when an AI tool names a source, find and read
that source. A reference that cannot be found is named as missing, never invented.

## How much was read

Record it at each citation: `full text`, `sections: <which>`, `abstract only`, or
`second hand: via <source>`. An abstract is admissible where it carries the fact used,
and not for anything the claim leans on. Second hand never supports a claim about what
a source says. A survey once described a paper as proposing a measure, which was true,
and left out that the same paper rejected the approach in question.

## Reading

- Say what the passage says before saying what it means, and keep the two apart.
- Say which edition and translation, and read the original's terms where they carry
  the argument. A translation is an interpretation.
- Read against the claim: the same author elsewhere, and the strongest critic.
- Do not quote selectively. Choosing passages after deciding the conclusion is fitting.
- Where sources disagree, keep both with their places and record the disagreement as
  a finding. Do not settle it by choosing the more convenient one.
- Traditions and testimony count as evidence of what people held and experienced. Say
  which you are claiming: that a tradition teaches something, or that it is so.

## Claiming nothing exists

"No one has studied this" carries the same burden as any claim, and is supported by a
search, not by its conclusion. A real search is forward citations from the works it
would have to cite, the reference lists of surveys that would name it, and full-text
search where available. Record it in `sources/searches/<topic>.md`: the queries verbatim, the
tool, what was found, what it does not cover. What may then be written is "to our
knowledge", never "this is new". A null result with no visible queries is treated as a
search never run, most of all when the answer flatters the work.

## Copyright

Copies of texts stay in `sources/`, out of git and out of anything published. Quote only as
much as the point needs, with the place. Before reproducing a whole work in anything published, confirm
it is in the public domain or licensed for that, and record how you know.
