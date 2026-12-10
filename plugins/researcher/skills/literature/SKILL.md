---
name: literature
description: The draft-time literature pass -- provenance for every value taken from outside, where the study's result and published ones part ways, attribution, and whether the result is new. Use once a result is going into a draft, or when the user asks what is already known about a result the study has produced.
---

# The literature pass

Prior work is retrospective in a study: nothing is justified by finding a publication that already says it, and work
is not paused mid-way to search for direction. This pass happens once, when a result is going into a draft. It does
four things, and records each beside the draft in `papers/<name>/literature.md`.

## 1. Provenance

Every value, equation or method taken from outside gets its source with a locator ("Smith 2019, Eq. 14", not "Smith
2019") and its read scope (`full text`, `sections: <which>`, `abstract only`, `second hand: via <source>`). A value
used as load-bearing needs at least the section it comes from, read.

## 2. Where the result and published ones part

Find the published results nearest the study's. Where they agree, say so with both numbers and their precision.
Where they differ, record the point of divergence -- both values, both methods, both parameter sets -- as a result.
It is not reconciled away, and the published value is not adopted because it is published.

## 3. Attribution

Find and credit the work that made the result possible: the ideas it builds on, not only the values it quotes.
Automated tools attribute poorly, so this is a deliberate search, not a recollection. Where a satisfactory
attribution cannot be made, the draft says so explicitly (Leiden Declaration on Artificial Intelligence and
Mathematics, 2026, recommendation 06).

## 4. Is it new

A claim that no prior work exists carries the same burden as any other, and is supported by a search whose queries are
recorded, not by its conclusion. Search forward from the anchors the result would have to cite, through the reference
lists of any survey that would name it, and in full text where available -- for a recent result, preprint servers
too: results now arrive days apart. Record the queries verbatim, the tools, what was found, and what the search does
not cover. What may then be written is "to our knowledge"; never "this is new". Anthropic checked a 2026 result was
new by downloading the 54 papers nearest it; the scale is the study's call, the recording is not optional.

Every source this pass adds goes through the `references` skill before the draft goes out.
