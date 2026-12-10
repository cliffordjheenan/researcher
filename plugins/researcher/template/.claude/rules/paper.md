---
paths:
  - "papers/**"
---

# Paper

Conversation informal, filed artifacts formal. A paper assumes an
outside-expert reader in the receiving domain, with full
precision and no project-internal shorthand.

The `paper` skill carries structure, figures, and the final-check
protocol; an `outlet` skill, made from a publication's own author
guidelines, carries that publication's form. This file carries what binds any draft.

## Honesty verbs

| Don't | Use |
|---|---|
| emerges | follows from / is |
| proves | confirms / verifies (state scope) |
| derives | obtains / computes / instantiates |
| exact | quantitative (state precision) |
| novel | to our knowledge / omit |
| matches | agrees to N decimal places |
| reproduces | produces Y vs. prior Z |
| confirms | consistent with [test] |

Not used: "obviously," "clearly," "trivially," "of course,"
"naturally," "evidently," "easy to see." Substitute the step or
the citation. Amplifiers deleted: "remarkably," "very,"
"incredibly," "enormously," "successfully," "unique."

## Citation is retrospective here

Prior work is not consulted to license a direction and is not
what makes a result believable -- a claim is justified by a
derivation whose chain is written out, or by output produced and
read. The literature pass happens once, when a result is going
into a draft, and it does two things: it fixes provenance for
every value taken from outside, and it locates where our result
and a published one part ways.

That parting is recorded at the point of divergence -- both
numbers, both methods, both parameter sets -- and stands as a
result. It is not reconciled away and the published value is not
adopted because it is published. Agreement with the literature is
not evidence for ours; disagreement is not an error.

## Citation format

Full bibliographic data, identically in every artifact that cites
it: all authors with initials, full title, venue or publisher,
volume, article number or page range, year, DOI or arXiv ID with
version. An incomplete reference is worse than a missing one.

A **locator** is required wherever a specific result, value,
equation, or method is taken: "Smith 2019" is not a locator,
"Smith 2019, Eq. 14" is. Without it the claim cannot be checked
by anyone, including a later session of this project.

A reference is resolved before it is filed -- the DOI opened, or
the arXiv abstract page at the cited version retrieved. A
citation assembled from memory and never resolved is treated as
fabricated until resolved. References are not invented: a missing
one is named as missing.

## Read scope

Every citation records how much of the source was read: `full
text`, `sections: <which>`, `abstract only`, or `second hand: via
<source>`. `second hand` is weaker than `abstract only` -- an
abstract is the authors' compression, a summary is someone else's,
written for their argument -- and never supports a claim about
what the source says. `abstract only` is admissible for provenance
where the abstract carries the fact used, and not for anything
load-bearing: a value, an equation, a method, or what the source
found. The failure this names happened: a survey described a paper
as proposing a measure, which was true, and omitted that the same
paper considered and rejected the approach this directory took --
absent from the abstract and the summary, present in the
introduction.

## Searching, and recording the search

A claim that no prior art exists carries the same burden as any
other claim, and is supported by a search whose queries are
recorded, not by its conclusion. A null result with no visible
queries is treated as a search never run -- most of all when the
answer flatters the work. A real search is forward citation
chasing from the anchors the result would have to cite, the
reference lists of any survey that would name it, and full-text
search where available. Recorded beside the draft: the queries
verbatim, the tool, what was found, what the search does not
cover. What may then be written is "to our knowledge"; never
"this is new".

## Naming

Names describe what the artifact is or computes, not what it is
for in a larger unverified programme. Do not pre-claim the result
a test is meant to confirm, and do not borrow prestige from named
figures.

## Write what does not already exist

The numbers our runs produced at full precision with the
parameters that produced them; our negative results; which
framing was taken and what was discarded; the exact point where
our result and a published one diverge. A source is cited at the
point of use, not re-narrated.

## Lean: the paper points, the code carries

Derivations, parameters and falsifiers live in the code's
docstrings and each Lean statement's description; the numbers live
in `runs/`. The paper carries the result and the argument, and
points to the exact code and run behind each claim at a fixed
commit, rather than restating them. A claim enters a draft only
with its `claims.md` status, and a proved or computed one only
after the user has accepted its statement.

## Tool and computational resource disclosure

Every draft has a section with this title (Leiden Declaration on
Artificial Intelligence and Mathematics, June 2026, recommendation
01; arXiv 2609.35334): the AI systems used and for what, the proof
assistant and library versions, the code and runs, at the commit
the paper cites. Responsibility for the correctness of the
arguments and results, and for the completeness and accuracy of
the citations, stays with the human authors (recommendation 04).
Credit is not given to an automated system (recommendation 05).

## Attribution, and where it cannot be made

Automated tools attribute ideas poorly, so the literature pass
makes a deliberate effort to find and credit what made the result
possible. Where a satisfactory attribution is not possible, the
paper says so explicitly (recommendation 06).

## Before a draft leaves

Every draft in the study is checked against these rules as they stand now, not as they stood when it was written: a
draft from before a rule existed is brought up to it. In particular, each one carries its own "Tool and computational
resource disclosure" section, true of that paper's own work, and its licence line; and its source holds no drafting
notes (outline instructions, workflow comments, pointers to unpublished files).

Every reference resolved by the `references` skill against its
DOI or arXiv record, at the cited version; a reference not found
is named as missing, never kept. Arxiv bans submitters for a year
on evidence of unchecked model-written errors or hallucinated
references (announced May 2026).

## Checkable by one reader, in one sitting

A paper is as short as its results allow: a qualified reader checks it in one sitting, by reading, not by trusting.
Length is a cost to that reader, never a sign of rigour.

- Each claim points to what carries it: a derivation in the paper, a test or Lean statement at a fixed commit, or a
  source with its exact place. The detail lives there, in the docstrings and the code, not repeated in prose.
- No framing for its own sake: no restating of known background beyond what the argument needs, no survey that does
  not bear on a result, no paragraph a referee would cut.
- The field's own terms throughout (the plugin's core rules, "The textbook's term, everywhere"). The author's own
  picture stays in `ideas/`, in their words; the paper says what the field calls it.
- A machine-checked part is reported by what it checks and its size, and kept as small as the statement allows: a
  short proof a person can follow beats a long one only a kernel can.

