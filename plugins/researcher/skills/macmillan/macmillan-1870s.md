# Measured specification: Macmillan mathematical setting, 1872-1878

**Status: Maxwell 1873 and Clifford 1878 measured; Thomson 1872 not yet. Clifford is the target and the package at `clifford.sty` carries every measured quantity below; the sections are in the order they were measured, and later ones correct earlier ones where they say so.**

Every entry states how it was obtained. Two provenance classes appear:

- `TEXT LAYER` -- derived from the OCR text stream embedded in the facsimile.
  Reliable for structure and wording, useless for dimension, weight or form.
- `MEASURED` -- taken off a rendered page image at stated resolution. Maxwell
  1873 only, at 501 ppi native, rendered with `pdftoppm -r 501 -gray`, no
  upsampling.

Nothing here is taken from recollection. Where a question is open it is listed
as open rather than filled in.

## Corpus

| source | year | printer | publisher | pages | native dpi |
|---|---|---|---|---|---|
| Maxwell, *A Treatise on Electricity and Magnetism*, vol I | 1873 | Clarendon Press, Oxford | Macmillan (publishers to the University) | 501 | **501** |
| Clifford, *Elements of Dynamic*, vol 1 | 1878 | not yet established | Macmillan | 240 | ~454 |
| Clifford, *Elements of Dynamic*, vol 2 | 1887 | C. J. Clay, at the University Press, Cambridge | Macmillan | 144 | 300 |
| Thomson, *Reprint of Papers on Electrostatics and Magnetism* | 1872 | not yet established | Macmillan | 678 | ~400 |

Held for comparison, not target: Hamilton, *Elements of Quaternions*, Longmans
1866 (2598 page images, the densest mathematical setting on disk); Thomson,
*Mathematical and Physical Papers* I-II, Cambridge 1882-84.

**Printer and publisher are different, and it is the printer whose style this
file measures.** The corpus above carries one imprint across at least two
printing houses (Clarendon at Oxford; Clay at Cambridge). Grouping by publisher
was the initial framing and is probably wrong; grouping by printer is the
correction. Colophons will settle the two unestablished rows.

## Resolution available, and what it permits

`MEASURED` (from the PDF image streams directly, not from a render):

    Maxwell 1873      2380 x 4008 px over a 4.75 x 8.00 in box    501 dpi (declared by the scan)
    Clifford v1 1878  1764 x 2786 px over a 3.89 x 6.50 in box   ~454 dpi
    Thomson 1872      2094 x 3393 px over a 5.13 x 8.60 in box   ~400 dpi
    Clifford v2 1887  1447 x 1994 px over a 4.82 x 6.64 in box    300 dpi

At 501 dpi one pixel is 0.144 pt. A hairline serif in a high-contrast face at
10 pt body is on the order of 0.15 pt and therefore lands on one to three
pixels. **Stroke-width measurements will be quantised at that scale and the
quantisation must be reported beside them.** Rendering above native resolution
gains nothing and is not done.

## The MediaBox is not the trim size

`MEASURED`. Clifford v1's page box is 3.89 x 6.50 in, smaller than any Victorian
octavo; the scans are cropped, or carry a scanner's assumed resolution. **No
absolute dimension in this file can be stated until the scale is recovered.**
Ratios and relative proportions are unaffected.

Three independent routes to the scale, none requiring the physical book:

1. **Quantised body sizes.** Victorian body type came in named sizes, not a
   continuum: Pica 12, Small Pica 11, Long Primer 10, Bourgeois 9, Brevier 8.
   The true scale is the one that lands the measured body on one of these.
2. **Printers' signature marks** at the foot of the first leaf of each gathering.
   Leaves between marks give the format directly, and format implies trim.
3. **Scan metadata.** Cornell holds Clifford v2 at shelfmark QA 846 C63 1878A v.2.

Routes 1 and 2 are genuinely independent -- one from typefounding, one from
bookbinding -- so agreement between them is evidence rather than one reading
taken twice.

## Structure of the page

### Running heads and article numbering

`TEXT LAYER`, Maxwell 1873, 230 pages matched by pattern.

The book is addressed by **numbered articles**, not by sections. Articles run
**6 to 370 across 425 folios**, monotone -- approximately one article per page.

The running head is a **mirrored pair carrying two different things**:

    verso     6.] DERIVED UNITS                     5
              8.] CONTINUITY AND DISCONTINUITY      7
             13.] FORCES AND FLUXES                11
             17.] RELATION BETWEEN FORCE AND POTENTIAL  15

    recto     2   PRELIMINARY                      [3
              4   PRELIMINARY                      [5
              6   PRELIMINARY                      [7

One side carries the **chapter** title and holds constant across the chapter;
the other carries the **topic of the articles standing on that page** and changes
page by page. The article number is bracketed, and the bracket mirrors across the
opening (`NN.]` against `[NN`).

**Open:** which side is verso and which recto, and whether the folio sits at the
outer or inner margin. Page-image parity alternates as expected but the
assignment cannot be made from a text stream. `MEASURED` pass will settle it.

### Figures

`TEXT LAYER`, Maxwell 1873.

Figures are **separate inserted plates, not in-text blocks**. Plate captions
carry a binder's instruction of the form `Vol. 2. To face p. 148. Fig. 6.`

Figure references appear on 27 pages of vol I, at page images 59, 178, 179, 180,
223, 230, 234, 236, 238, 241, 243, 255, 264, 291 and others.

**Suggestive only, not established:** the OCR renders body text cleanly and
garbles plate lettering badly on the same page. That is consistent with plate
labels being engraved rather than set in type, but an OCR failure is not
evidence of a letterform and this must be settled by eye.

## Open, awaiting the measured pass

Page canon: trim, text block, four margins, and whether the block follows a
construction. Type: body size, leading, x-height, cap-height. Type
identification by metric: stroke contrast, serif bracketing, terminal form.
Whether marginal notes exist at all -- asserted earlier in conversation from
recollection, still unverified. Math setting: inline against display policy,
equation-number placement, delimiter construction, operator spacing. Figure
stroke-width distribution along a path. Hatch spacing and angle against tone;
stipple. Whether plate labels are engraved or typeset. Footnote marks. Chapter
openings.


---

# MEASURED -- Maxwell, *Treatise*, vol I, Clarendon Press 1873

All from `pdftoppm -r 501 -gray`, native resolution, no upsampling. One pixel
is 0.144 pt. Every figure below carries its page and its quantisation.

## Type and page, from p. 59 of the scan (folio 21, article 22)

    text block        4.024 x 7.315 in
    measure           289.7 pt  (line length)
    leading           87 px = 12.50 pt   (single sharp autocorrelation peak)
    x-height          31 px = 4.46 pt    (steepest-gradient edges, n = 7 lines)
    implied body      9.3 - 10.6 pt depending on the x-height/em ratio assumed

**Scale check.** Victorian body type is quantised to named sizes. An x-height of
4.46 pt lands the body on **Long Primer (10 pt)** for an x-height/em ratio near
0.44, which is ordinary for the period. The scanner's declared 501 ppi is
therefore consistent with a real named body size, and is treated as honest.
This is one of the two independent routes; signature marks remain unchecked.

## The face is in the Scotch / British Modern family, not a Didone

Stroke widths in body text, perpendicular, by distance transform:

    p5   0.287 pt      p50  0.862 pt      p95  1.150 pt
    CV 0.336     p75/p25 = 1.58

Horizontal-run contrast, stem against hairline: **p90/p10 = 3.00**.

Reference ranges: old-style (Caslon) about 2 to 2.5; Scotch Roman and British
Modern about 3 to 4; Didone (Bodoni, Didot) 6 and above. **The measurement puts
this in the Scotch family.**

*Correction on the record.* Reading the rendered page by eye, this agent called
the face "a Modern/Didone -- high contrast". The measurement says moderate
contrast. The visual impression was wrong and the metric is what stands.

*Quantisation.* The hairline is 3 to 4 px, so the ratio is integer-quantised and
the true value lies in roughly 2.7 to 3.3. Letterpress ink spread thickens
hairlines relative to the punch, so **3.00 is a lower bound** on the design
contrast of the type as cut.

## Plate line work is uniform width

From plate p. 491, *Lines of Force between two Plates*, `FIG. XII. Art. 202.`
Perpendicular width by distance transform:

    field lines, open grid    median 0.643 pt   CV 0.180   p75/p25 = 1.41
    dense mesh and boundary   median 0.575 pt   CV 0.338
    body text, same book      median 0.862 pt   CV 0.336   p75/p25 = 1.58

**The plate lines are thinner than the type stems, and markedly more uniform.**
The type has genuinely bimodal widths; the plate lines do not. At 4 to 6 px per
line the distance transform is lattice-quantised, and a CV of 0.18 is close to
what quantisation alone produces, so the honest statement is: **no modulation
along the stroke was detected above the quantisation floor, which is about
20 per cent of the line width.**

*Correction on the record.* This agent asserted, from recollection, that the
period's figures carry "variable-width strokes, line swelling and tapering under
the burin", and proposed building the renderer around that. **The measurement
contradicts it.** The renderer draws uniform-width strokes. Whatever gives these
plates their character, it is not stroke modulation.

*Scope.* One plate. Other plates in the volume are unmeasured and may differ,
particularly any carrying tone.

## What the plates do instead

- **Engraved script lettering, not type.** "Lines of Force between two Plates."
  and "For the Delegates of the Clarendon Press" are an engraver's hand.
  Corroborated independently: the OCR layer renders body text cleanly on the
  same volume and garbles this lettering badly.
- **Addressed by article, not page**: `FIG. XII.` over `Art. 202.`
- **No hatching and no stipple on this plate.** Pure line. Apparent tone in the
  capacitor region is built from the density of the grid itself.
- **Gathered at the back**, pages 466 to 501 of the scan, not distributed through
  the text. An earlier text-layer reading of a caption as a binder's instruction
  ("to face p. 148") came from vol II and does not describe vol I's arrangement.

## Running heads and articles

`MEASURED`, two pages observed, confirming the text-layer pattern:

    recto    22.]  SOLENOIDAL DISTRIBUTION.        21
            116.]  EQUILIBRIUM ALWAYS UNSTABLE.   141

Folio is odd on both, so both are rectos: **article number at the inner margin,
folio at the outer**. Running title in letterspaced caps. Articles are also
marked inline in the text, opening a paragraph as `22.]`.

## Marginal notes: not present

`MEASURED`, two pages. Margins carry no notes, only occasional scan specks.

*Correction on the record.* This agent asserted in conversation that Clifford and
Thomson "both use" shoulder notes carrying a running summary, and proposed
building a document architecture around them. **Not observed in Maxwell 1873.**
Clifford and Thomson are still unmeasured and the claim remains open for them,
but it must not be carried into the design until a page shows it.

## Still open

Trim size, still unrecovered: the scans are cropped inside the leaf, so margins
cannot be measured and only the text block is known. Math setting in detail.
Chapter openings, footnote marks. Hatching and tone on other plates. Clifford
and Thomson entirely. Whether the Scotch reading survives a second volume.

---

# Margins: not recoverable from these scans

`MEASURED`, and this is a negative result rather than a pending item.

## Every scan is cropped inside the leaf

Tested by looking for a brightness discontinuity at the frame border, the
signature a leaf or board edge leaves against a scanning backdrop.

    Maxwell 1873, p.1 (board)     uniform dark to the frame, max border gradient 1.8 grey levels
    Maxwell 1873, p.3 (leaf)      uniform paper-bright, max border gradient 0.5
    Clifford 1878, p.60           no edge (confirmed by eye, not statistics)
    Thomson 1872, p.80            no edge
    Hamilton 1866, p.90           no edge

Page-image sizes across Maxwell's 501 pages: 494 at 2378 x 4004, four at
2488 x 4004 (front matter), the board at 2756 x 4270, the back board at
2678 x 4316. **No page captures an edge.** The four larger frames carry more
leaf, not the edge of one.

*Method note.* A first pass flagged Clifford, Thomson and Hamilton as having
"strong border edges" on a gradient threshold of 8 grey levels. **That was a
false positive**: rendering the page and looking at it shows vignetting and
page-curvature shading, not an edge. The statistic was measuring the scanner.

## What is established instead

**Format: octavo.** `MEASURED` from signature marks in Maxwell's foot margin,
which the crop preserved:

    B  p39   B2 p41      D  p71   D2 p73      L  p183  L2 p185
    c  p55               E  p87   E2 p89      T  p313  T2 p315
                                              Y  p361  Y2 p363

Consecutive letters fall **16 pages apart, that is 8 leaves per gathering**,
with the first and second leaf of each gathering signed in the standard way.

**Leaf dimensions are bounded below**, since the crop lies inside the leaf:
wider than 4.75 in and taller than 8.00 in. That **excludes foolscap, crown and
large crown octavo** and leaves demy octavo or larger.

| format | trim | admissible | margins if so (horiz, vert) |
|---|---|---|---|
| Crown 8vo | 5 x 7.5 | excluded by height | -- |
| Large Crown 8vo | 5.125 x 7.75 | excluded by height | -- |
| **Demy 8vo** | 5.625 x 8.75 | admissible | 1.60, 1.43 |
| Medium 8vo | 6 x 9.5 | admissible | 1.98, 2.18 |
| Royal 8vo | 6.125 x 10 | admissible | 2.10, 2.68 |

**Margins on a recto, visible portion only** (Maxwell p.59, folio 21):
inner at least 0.104 in, outer at least 0.623 in. The asymmetry is the right way
round for a recto and indicates the crop bit harder into the inner edge. These
are lower bounds, not margins.

## The canon question is answerable without the trim

The text block measures 4.024 x 7.315 in, a proportion of **1 : 1.818**.

Every standard octavo leaf proportion falls between 1.47 and 1.63. A
same-proportion canon -- Van de Graaf, or the golden canon -- requires the text
block to share the page's proportion. **1.818 lies outside the whole range, so
those canons are excluded for this book**, whichever admissible trim turns out
to be right. The block is proportionally taller than any octavo leaf it can sit
on.

## To close this

One of:

1. A different digitisation of any of these four books whose frame includes the
   leaf edge.
2. The catalogue record's physical dimensions. Internet Archive item pages
   carry them, and Cornell holds Clifford v2 at QA 846 C63 1878A v.2. Requires
   network; not available in this session.

Until then the page canon is specified by **text block and proportion**, which
are measured, and not by margins, which are not.

## Clifford's running heads differ from Maxwell's

`MEASURED`, Clifford v1 p.60, folio 48, a verso:

    48        DYNAMIC.

Folio at the outer margin, chapter title centred, and **no article number in
the running head** -- where Maxwell carries one at the inner margin. Different
printers, genuinely different systems. This is the first confirmed divergence
inside the corpus and supports grouping the specification by printer rather
than by the Macmillan imprint.

**No marginal notes on this page either.** Two books observed now, neither
carrying them.

---

# MEASURED -- Clifford, *Elements of Dynamic* vol 1, Macmillan 1878

Selected as the **figure target**. Rendered with `pdftoppm -r 401 -gray`, native resolution.
One pixel is 0.180 pt. Page frame 4.14 x 6.72 in, cropped inside the leaf.

## Why this target is the tractable one

Clifford's figures differ from Maxwell's in three ways, all of which reduce work:

| | Maxwell 1873 | Clifford 1878 |
|---|---|---|
| placement | plates gathered at the back, pp. 466-501 | **in-text**, in the text column |
| labels | engraver's script hand | **typeset italic**, same face as the body |
| reference | `FIG. XII.` over `Art. 202.` | `Fig. 1.` centred above, in type |
| wrap | none, full-page plates | full-width, **and inset with text wrapping** (p.135) |

Typeset labels mean the figure renderer needs no separate lettering model: label
glyphs come from the same font as the text.

## Line weight

Perpendicular width by distance transform, figure zone of p.49 (book p.37,
`Fig. 1.` and `Fig. 2.`, the Lissajous constructions):

    figure strokes    p5 0.508   p50 0.803   p95 1.077 pt    CV 0.239
    body text, same page   p5 0.359   p50 1.077   p95 1.295 pt    CV 0.280

**Uniform weight. No hierarchy between visible and hidden edges** -- the p.135
tetrahedron draws hidden edges at the same weight as visible ones.

### SUPERSEDED -- a ratio that did not survive a larger sample

A first measurement on a single page (p.49) gave figure line 0.803 pt against
body stem 1.077 pt, a ratio of **0.746**, and Maxwell's plate gave 0.643/0.862 =
**0.746** likewise. That agreement to three figures across two printers was
reported as a candidate spec rule.

**It does not survive.** Re-measured over sixteen pages with figure regions
isolated by their detected bounding boxes rather than by vertical zone, the
ratio is **0.944 with a standard deviation of 0.201**, ranging 0.707 to 1.342.
The single-page figure came from splitting one page into "figure rows" and "text
rows" by position, which mixed content; classifying by component geometry is the
better method and gives a different answer.

**The corrected statement:** figure line weight and body stem weight are the
same to within the resolution the scan can resolve.

## Dash pattern

Dashes isolated as small elongated connected components (major extent at least
three times minor), then grouped into collinear lines and the period taken from
successive centroid spacings.

    dash length            3.41 pt   (IQR 17-21 px)
    period, vertical       4.22 pt   over 9 lines, 61 intervals
    period, horizontal     4.40 pt   over 12 lines, 82 intervals
    gap                    0.8 - 1.0 pt
    duty cycle             0.78 - 0.81

**The dash is long and the gap is short** -- roughly a 3.4 pt dash with a 0.9 pt
break, nearly four fifths ink. This is unlike the even 0.5 duty of a modern
dashed line, and it is the single most distinctive quantity measured so far.

*Caveat.* Dash length is the bounding-box major extent over all 176 dashes
including diagonals, where a bounding box overestimates. Dash length is
therefore a slight over-estimate and the gap a slight under-estimate. The
vertical and horizontal periods, measured separately, are not affected.

## Labels

    figure label glyph height   3.23 pt   (median, 81 components)
    body glyph height           4.85 pt   (median, 412 components)
    ratio                       0.67

**Figure labels are set at about two thirds the body size**, in italic, from the
text face. Points are lettered `a b c A B C f g h` with primes.

## Line vocabulary, complete

From p.49 and p.147 (book pp. 37 and 135):

- **solid** for the primary construction
- **dashed** for projections and auxiliary lines
- nothing else -- no third weight, no colour, no arrowheads observed
- **no fill, no hatching, no stipple anywhere**
- curves are instrument-smooth: true circles, Lissajous figures with clean
  crossings
- hidden edges drawn, at the same weight as visible ones

## Page, for the record

    leading          57 px = 10.23 pt      (Maxwell: 12.50 pt)
    measure       3.484 in = 250.8 pt      (Maxwell: 289.7 pt)

Clifford is set more tightly and to a narrower measure than Maxwell.

Running heads confirmed over six pages (37, 59, 96, 135, 174, 209): chapter or
section title centred in letterspaced caps, **folio at the outer margin, no
article number in the head**. Section headings centred in letterspaced caps with
generous space above and below. Extra leading between paragraphs. Displays are
centred and **usually unnumbered**, where Maxwell numbers his at the right
margin.

Signature mark observed at book p.209: `C.` at the foot left, `14` at the foot
right, so Clifford's format can be recovered the same way Maxwell's was if
wanted.

## Still open for Clifford

x-height and stroke contrast, hence the face and the implied body size. Trim and
margins, blocked by the same crop. The inset-wrap geometry on p.135 -- figure
width, gutter between figure and text, and how the wrap interacts with
justification.

---

# Clifford, complete survey of vol 1

Every figure in the volume located automatically, then measured. Detection:
render all 240 pages at 150 dpi, take connected components whose extent exceeds
any glyph (>= 34 px, about 0.23 in), cluster by vertical proximity. Measurement:
re-render selected pages at 401 dpi native.

## How illustrated the book is

    210 figure regions on 153 of 240 pages          64 per cent of pages
    1.39 figures per illustrated page
    50 pages carry two or more; maximum on one page is 3

## Size

Width as a fraction of the measure (median measure 3.467 in = 249.6 pt over 148
pages):

    min 0.08    p25 0.27    median 0.34    p75 0.45    max 1.07

    0.1-0.2  ######  13
    0.2-0.3  ##############################  60
    0.3-0.4  ###########################  54
    0.4-0.5  ##################  37
    0.5-0.6  ########  17
    0.8-1.0  #####  11

**The characteristic Clifford figure is about one third of the measure wide**,
median 0.91 in tall, aspect (w/h) median 1.34. Only 5 per cent run to the full
measure.

**There are no full-page figures in vol 1.** The two detections taller than 3 in
were both end-matter artifacts -- the back board of the binding (p.240) and a
UCLA library return slip (p.238). The largest genuine in-text figure is book
p.139 at 3.71 x 2.53 in: full measure wide, about a third of the text height.

## Placement: always right, never mirrored

    set right, text wraps left     149   73 per cent
    centred                         41   20
    full measure                    10    5
    set left, text wraps right       5    2

A spread-mirrored layout would put side-set figures at the **outer** margin,
flipping between recto and verso. Tested against page parity (book page = PDF
page - 12, verified on four pages):

    on recto, set to outer (right)   70/74   95 per cent
    on verso, set to outer (left)     1/80    1 per cent
    at the right regardless of parity  149/154   97 per cent

**Figures sit at the right of the column whatever the page parity.** The
mirrored-spread hypothesis is refuted. Confirmed by eye on book p.10, a verso,
where the figure is at the right and the text wraps left.

Displayed equations falling inside a wrap stay within the **narrowed** measure;
they do not break out to full width.

## Line weight, sixteen pages

Figure regions isolated by bounding box, perpendicular width by distance
transform:

    figure line   median 0.803 pt   p25 0.718   p75 1.077   CV 0.272
    body stem     median 0.803 pt
    ratio         mean 0.944   sd 0.201   range 0.707 - 1.342

At 401 dpi a line is 4 to 6 px, so measured widths fall on the discrete values
0.718, 0.803, 1.016, 1.077 pt and the scan resolves roughly three distinct
weights. Per-page ratios are therefore ratios of quantised values, and most of
the spread is quantisation rather than real variation.

**Uniform weight, no hierarchy.** Hidden edges of the p.135 tetrahedron are
drawn at the same weight as visible ones.

## Dash: measured, and under-sampled

Restricted to figure regions, only 39 dashes were found across the sixteen
pages, median 6.28 pt with an interquartile range of 3.41 to 7.45 pt. The
single-page measurement on p.49 found 176 dashes with a tight distribution at
3.41 pt.

**Whether dash length scales with figure size is unresolved.** Only two figures
in the sixteen-page sample carried enough dashes to test it (n = 2). The two
that did are both large figures with long dashes, which is consistent with
scaling, and consistent with coincidence. **This is the open question a wider
sample would close.**

## Type

    x-height    4.49 pt      implied body 9.35 - 10.20 pt, so Long Primer (10 pt)
    contrast    3.33         Scotch / British Modern, same family as Maxwell's 3.00
    leading    10.23 pt      set nearly solid  (Maxwell: 12.50 pt, leaded)
    measure   249.6 pt       (Maxwell: 289.7 pt)

Both books are Scotch-family at a 10 pt body. Clifford is set tighter and
narrower.

## Chapter openings

Book p.1, and the rule differs from a text page:

- **Sink of about 22 per cent of the page** before the first line.
- Three centred heading levels, descending, all letterspaced caps:
  `BOOK I. TRANSLATIONS.` then `CHAPTER I. STEPS.` then `INTRODUCTION.`
- **No running head.** The folio moves to the foot.
- Opening words in small caps (`JUST as Geometry ...`). No drop cap.

## Signatures, and the format

Foot of book p.1: `C.` at the left, `1` at the right. Foot of book p.209: `C.`
and `14`. Since 209 = 16 x 13 + 1, the numeral is the **sheet number** on the
first leaf of each gathering and `C.` is a volume mark.

**16 pages per gathering: Clifford is octavo**, established independently of
Maxwell, whose signature letters gave the same interval.

## Table of contents

- `CONTENTS.` / `BOOK I. ...` / `CHAPTER I. ...` in three descending centred cap
  sizes.
- `PAGE` column header in small caps above the folio column.
- Entries flush left in upper and lower case, **not** indented under chapters.
- Folios flush right.
- **Dot leaders at a 17.76 pt pitch** (IQR 36-38 px at 150 dpi, so a regular
  pitch). Modern leaders run 4 to 6 pt; these are three to four times sparser.

Provenance note: the TOC carries the shelfmark `QA 846 C612 V.1` and p.238 is a
UCLA Southern Regional Library Facility slip, so this scan is UCLA's. Our
`library` notes record Cornell for vol 2. Different institutions, different
volumes.

---

# MEASURED -- the hand-cut line, Clifford vol 1

Added 2026-09-11. The figure lines read as cut rather than plotted, and the
question was whether that is a measurable deviation from straightness or an
impression. Three figures at the scan's native 401 dpi (one pixel is 0.1796
pt): book p.10 (scan 22, the four-steps tetrahedron), p.37 (scan 49, the
Lissajous constructions), p.135 (scan 147, the two-spins parallelepiped).

## Method

Straight strokes located by a Hough transform over the ink mask of the figure
region. For each stroke, the perpendicular ink centroid is taken per pixel
along it; a least-squares line is fitted to those centroids over the longest
run free of crossings and labels (ink count within 0.6 to 1.5 of the stroke's
median, at least 120 px long); the residual is split by a Gaussian of 3 px
into a low-frequency part, the wobble, and a high-frequency remainder. The
correlation length is the lag at which the wobble's autocorrelation falls to
1/e.

**Null.** A synthetic straight line 4.5 px wide, anti-aliased at the same
resolution, through the identical pipeline:

    wobble rms 0.0062 pt    hf rms 0.0478 pt    corr 0.90 pt

Script: measurement session's scratchpad `wobble/measure.py`; the numbers
below are its output read the same session.

## Result, 13 strokes of 29 to 70 pt

    wobble rms        median 0.0600 pt   IQR 0.0433 - 0.0803    (null 0.0062)
    hf rms            median 0.0417 pt   IQR 0.0302 - 0.0587    (null 0.0478)
    correlation       median 1.80 pt     IQR 1.26 - 2.51        (null 0.90)
    peak-to-peak      0.08 - 1.04 pt over a stroke

The wobble is ten times the null and the high-frequency part is at the null,
so the high-frequency part is pixel and edge noise and the wobble is the cut.
**As a fraction of the 0.803 pt stroke the wobble is about 0.075 rms,
correlated over about 2.2 stroke widths.** Two of thirteen strokes run higher
(0.14 to 0.19 pt rms, peak-to-peak above 1 pt): slow bending over a long
stroke rather than roughness. The median is what the renderer carries; the
tail is not modelled.

## Emphasis weight exists

p.135 draws the two representative lines `ab`, `cd` heavier than the rest:

    emphasis    7 - 8 px   = 1.26 - 1.44 pt
    ordinary    4 - 5 px   = 0.72 - 0.90 pt
    ratio       about 1.7, integer-quantised

*Correction on the record.* The survey section above states "no third weight"
and "no hierarchy". That held for hidden against visible edges and for the
sixteen-page sample; it does not hold in general. The line vocabulary is three
weights, not two: ordinary, dashed, and emphasis.

## Not measured

Line ends. The strokes end soft, which is ink spread, and no profile was
taken. Curves: the wobble was measured on straight strokes only and is
assumed to carry to curves at the same amplitude per unit length.

---

# MEASURED -- paragraph and display spacing, Clifford vol 1

Added 2026-09-11, book p.10 (scan 22) at 401 dpi, left part of the measure
clear of the figure. Baseline-to-baseline pitch from the bottom edge of each
ink band; the normal pitch is 57 px = 10.23 pt, the measured leading.

    paragraph break     87, 88, 89, 95 px  ->  extra 5.4 - 6.8 pt   (0.53 - 0.67 line)
    display, above/below  67 - 79 px      ->  extra 1.8 - 4.0 pt

The paragraph gap is a **6 pt lead** -- a nonpareil slug, a standard piece
of spacing material -- and is carried as 0.6 of the body. Displays carry a
lead of about 3 to 4 pt above and below, carried as 0.35 of the body.

*Correction on the record.* The package had `\parskip` at zero and the
display skip at a full line. Both were unmeasured defaults; both are now
measured and neither was right.

---

# The face, chosen by measurement

Added 2026-09-11. No free digital face is the type Clifford's printer used, so
the choice was made by putting four candidates available to tectonic through
the pipeline used on the facsimile: a paragraph at a 10 pt body, rendered at
401 dpi, stroke width by distance transform at the medial axis, contrast as
the p90/p10 of horizontal ink runs, x-height from a line of x-height letters.
Facsimile figures from book p.10, same pipeline, same resolution.

    face              x-height   DT p5/p50/p95 pt        CV     h-run contrast
    facsimile p.10      4.49     0.359 0.718 1.077     0.351       2.67
    Latin Modern        4.31     0.359 0.613 0.718     0.338       3.00
    Old Standard        4.67     0.359 0.718 0.803     0.348       2.50
    TeX Gyre Schola     4.67     0.359 1.016 1.077     0.351       3.33
    TeX Gyre Termes     4.49     0.359 0.718 1.077     0.433       2.67

Termes reproduces the facsimile's distribution bin for bin and is the wrong
letterform: a 1931 newspaper face, wide-set, with none of the ball terminals
or the narrow `a` and `g` of the page. Old Standard is the revival of exactly
this family of 19th-century Modern faces and is, by eye against the
facsimile, the same design; it renders lighter at the hairlines than the
inked page because a clean outline carries no ink spread. An outline stroke
of 0.4 (fontspec `FakeBold`) stands in for the spread; at 401 dpi the stroke
percentiles are quantised to 2, 4 and 6 px and cannot rank 0.2 against 0.7,
so the value is set by eye against the facsimile at native resolution and is
recorded as chosen, not measured.

**Old Standard, FakeBold 0.4, is the face.** Mathematics is set from the same
files through unicode-math, letters and digits only; operators, relations and
Greek come from Latin Modern Math because Old Standard's italic theta is the
open form and the facsimile's is closed.

## Ink density of figure lines: same as the type

Checked because a cross-section profile averaged along a stroke showed a core
lighter than the type's. At the medial axis, per pixel, the figure strokes are
93 to 100 per cent of the text's ink density on three pages (p.10 0.93, p.135
0.97, p.37 1.00). The lighter average was the wobble smearing the profile.
Figure lines are drawn at full ink, and no opacity is applied.

---

# MEASURED -- colour: Byrne's *Euclid*, Pickering 1847

Added 2026-09-11. The Clifford facsimile carries no colour on any text page
(chroma scan of all 240 pages: only the boards and a library slip register),
so colour in a mathematical book of the period has to be measured elsewhere.
The source is Oliver Byrne, *The First Six Books of the Elements of Euclid*,
William Pickering, London 1847, printed by Charles Whittingham at the Chiswick
Press: four inks -- red, yellow, blue, black -- from woodblocks, one pass
each, on a Caslon text. Internet Archive item
`ByrneOFirstSixBooksOfTheElementsOfEuclid1847`, page images at 600 ppi (one
pixel is 0.12 pt). Seven pages measured: scan 0030, 0070, 0087, 0088, 0094,
0099, 0276 (book pp. 37, 54, 55, 61, 66, 243 and a text page).

## Method

Paper: median of the brightest 40 per cent of the page interior. Fills:
connected regions of non-paper pixels after a 3 px opening (which removes
type and thin lines), at least 4000 px in area, classified by hue at the
median of an interior eroded by 12 px; only fills whose luminance varies by
less than 15 per cent are kept, since a larger variation means the region
merged with type or a line. Each ink is reported as a **transmittance** --
ink RGB divided by paper RGB, per channel -- which is what a filter model
uses and cancels the scanner's illumination to first order. Edge: 10-90 per
cent transition across the fill's left edge at mid-height.

## The inks

    ink      n   transmittance (R, G, B)    within-fill cv   edge 10-90
    red     17   0.974  0.315  0.145            0.035          0.96 pt
    yellow  12   0.982  0.694  0.069            0.028          1.44 pt
    blue    12   0.092  0.280  0.433            0.073          0.42 pt
    black    2   0.106  0.105  0.072            0.099          0.78 pt

    paper of this scan   #e6e0ce (greyer than the Clifford scan's #f9efc8;
                          different scanner, different paper, and the
                          transmittance is what transfers, not the RGB)

Applied to Clifford's measured paper `#f9efc8`, the inks on our page are

    red     #f34b1d      yellow  #f5a60e      blue  #174357      black  #1a190e

(The first filing of this line truncated instead of rounding -- `#f24b1d`,
`#f4a60d`, `#164356` -- and the crate's exact-value test caught it.)

Type edges on the same pages are 0.4-0.5 pt; the colour blocks' edges are two
to three times softer. Fills are flat to about 3 per cent, which is more
variation than the paper's own 0.8 per cent: a fill carries its own faint
mottle and does not show the paper's grain through it.

## Boundaries, and why there is no overprint

Where two large blocks meet (p.54, red against yellow over about 2 in) a
black rule about 2.9 pt wide runs between them: the keyline that hides
registration error. Where small blocks meet with no keyline (the same page's
equation blocks, five rows sampled) red and yellow abut within 0.12-0.24 pt
with no paper gap and no dark overlap strip.

Vermilion and chrome yellow are opaque pigments; an overprint would not
multiply, it would cover. The printer avoided overprints and the measurement
found none, so **the model for our figures is flat opaque spot fills that
never overprint**, abutting within a quarter point or separated by a black
rule. The multiply rule applies to one thing only: an ink's colour on the
paper is paper times transmittance, which is how the four values above were
obtained. A continuous colour scale does not exist in this vocabulary; a
signed field is red where positive, blue where negative, paper where it is
nothing.

## Not measured

The registration of a colour block against the black type (no page sampled
has a black outline on a small block). Tone by stipple or hatch: none seen
on the seven pages. Byrne's own page and type, which are Pickering's and not
this setting's.
