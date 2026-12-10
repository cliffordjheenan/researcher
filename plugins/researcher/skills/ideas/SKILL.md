---
name: ideas
description: Records an idea of the user's in ideas/, verbatim and dated, before anything is built from it. Use when the user brings a picture, an analogy or a half-formed idea they want kept, or when reading or writing a file in ideas/. Ask first if they have not said to keep it.
---

# Ideas

An idea file records a picture as it arrived, in the words it arrived in, before any formalization. It is not a claim
and is not read as one. The first formalization of an intuition is usually wrong, and once it exists the original is
hard to recover, because the vocabulary overwrites it. When a framing is discarded, work restarts from here.

Citation and the rest of the discipline do not apply here: an idea file may say "is exactly like". What does apply:

- **Verbatim.** The user's words as given, untidied, not translated into a field's terms. Paraphrase destroys it.
- **Dated and frozen.** A changed picture is a new dated section; the earlier one stays.
- **Claude's additions marked,** under `Agent notes` below a rule. If Claude supplied a technical term in conversation,
  note that, so a later reader can tell whose words were whose.
- **Small.** One picture a section. Numbers go in a test, outcomes in the journal.
- **The user's choice.** Keep it only with their agreement. Not every passing thought is meant to be kept.
- **Restated, below the words** (unless the study's CLAUDE.md says `Ideas restated: no`: then only a word used
  outside its standard meaning is flagged, under Agent notes). Claude restates the idea in the field's terms, as a referee would: the idea
  precisely, each of the user's words beside the term it stands for, and what the framing got wrong, plainly. A
  revision is a new dated restatement; the recorded words are never edited.
- **Work is built on the restatement.** Nothing outside `ideas/` -- code, comments, tests, claims, plans, papers --
  quotes the user's words or uses their coined terms.

```
# <slug>

## YYYY-MM-DD

<the picture, verbatim>

---

### Restated

<the idea precisely; each word mapped; what the framing got wrong>

### Agent notes

<questions, extensions marked [CONJECTURE]>
```

When work is built on an idea, that work names the file and dated section. The idea file itself is not moved or edited.
