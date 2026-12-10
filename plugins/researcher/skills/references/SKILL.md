---
name: references
description: Checks that every reference in a draft exists and says what the draft says it does, against its DOI or arXiv record, before the draft goes anywhere. Use before a draft is shared, submitted, posted or archived, or when a reference is added to sources/references.bib.
---

# Every reference checked

A reference assembled from memory counts as fabricated until it is resolved. arXiv announced in May 2026 a one-year
ban on evidence of unchecked model-written errors or hallucinated references, and each author answers for every
reference (the Leiden Declaration, 2026, recommendation 04). So no draft leaves with a reference that has not been
looked up.

## For each reference in the draft

1. **Resolve it**: open its DOI (doi.org/<doi>) or its arXiv abstract page at the cited version
   (arxiv.org/abs/<id>v<n>). A book without either: its publisher's page or a library catalogue record.
2. **Compare** the record with the entry: every author, the title, the venue, the volume and pages or article number,
   the year, the version. Correct the entry to the record.
3. **Check the locator**: the equation, page or section the draft cites exists in the source and says what the draft
   says it does. This needs the source read at that place -- the abstract does not carry it.
4. **Record** in `papers/<name>/references-checked.md`: the key, how it was resolved (the URL), the date, what was
   corrected, and the read scope at the cited place.

A reference that cannot be resolved is named as missing in the draft or removed, never kept as it stands.

## Before the draft leaves

- Every entry in the draft's bibliography appears in `references-checked.md`, dated after its last change.
- Every citation in the text points to an entry that is there.
- Nothing is cited that was only read second hand for a claim about what the source says.

Sharing, submitting and posting are the user's word.
