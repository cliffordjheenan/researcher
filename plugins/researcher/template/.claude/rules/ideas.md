---
paths:
  - "ideas/**"
---

# Ideas

An idea file records a picture as it actually arrived, in the words
it arrived in, before any formalization. It is not a claim and is
not read as one.

## What it is for

The first formalization of an intuition is usually wrong, and
once it exists the original picture is unrecoverable: the
vocabulary of the formalization overwrites it, and what gets
defended afterward is the frame rather than the idea. The idea file
is the copy that survives that. When a frame is discarded, work
restarts from the idea, not from the failed frame.

## Does not apply here

Citation, falsifiers, honesty verbs, reduction to known physics.
An idea may say "emerges," "matches," "is exactly like." It
describes a picture; it does not assert a result. Reserved words
still do not appear, because there is no result to reserve them
for.

## Does apply

- **Verbatim.** The user's words are recorded as given. The agent
  does not translate them into domain vocabulary, substitute the
  technical term, name the field the picture "really" belongs to,
  or tidy the grammar. Paraphrase destroys the artifact.
- **Dated and frozen.** A changed picture is a new dated section
  appended below; the earlier one stays unedited.
- **Agent additions marked.** Anything the agent adds -- a
  question, an extension, a pointer -- goes below a rule under
  `Agent notes`, never mixed into the recorded text. If the agent
  has already supplied a technical term in conversation, that is
  noted there, so a later reader can tell which words were the
  user's and which were handed to them.
- **Small.** One picture per section. Computation, results, and
  status do not go here: numbers belong in a test and its run,
  outcomes in the journal. An idea file that accumulates results has
  become a lab notebook in the wrong place, and its original
  picture is then the hardest thing in it to find.

## Restated

Below the recorded words, the agent restates the idea in the
field's own terms, the way a referee would put it to the author --
unless the study's `CLAUDE.md` says `Ideas restated: no`, for a user
who already writes in the field's terms. Then there is no Restated
section; the agent notes only a word used outside its standard
meaning, under `Agent notes`.

- **The idea, precisely.** The claim or question it amounts to, in
  standard terms, short enough to be checked by someone who never
  saw the original words.
- **Each word mapped.** The user's words or images, each beside the
  term it stands for (for instance: "two ice-cream cones" -> the
  future and past light cones of an event).
- **What the framing got wrong.** Where the original is imprecise,
  mistaken or untestable as stated, said plainly with the reason.
  An idea with a wrong framing can still hold a right question.

The restatement is the agent's and can be revised as understanding
improves: a revision is a new dated restatement below, the earlier
one left in place. The recorded words are never edited.

## File shape

```
# <slug>

## YYYY-MM-DD

<the picture, verbatim>

---

### Restated

<the idea precisely; each word mapped; what the framing got wrong>

### Agent notes

<questions, extensions marked [CONJECTURE], contamination warnings>
```

## Leaving the idea

A picture is taken up when a test in `compute/crates/` or a statement
in `compute/lean/` is written against
its restatement; that test's docstring names the idea file and the dated section
it was built on. Work is built on the restatement, never on the
recorded words: nothing outside `ideas/` -- code, comments, tests,
claims, plans, papers -- quotes the user's words or uses their
coined terms. The idea file is not moved or edited when this
happens. It stays as the record of the picture before a frame was
chosen.
