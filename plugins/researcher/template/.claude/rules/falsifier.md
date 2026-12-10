---
paths:
  - "compute/crates/**"
  - "papers/**"
---

# Falsifier

Binds any test, threshold, or criterion: how a falsifier is
built, what is recorded beside it, and what happens when it
fires. The claim-level discipline it serves is in the researcher plugin's core rules, "Honesty".

## Falsifier hygiene

A threshold is worthless if it bounds a quantity whose scale was
never computed. Four things about the bounded quantity are
computed and recorded beside the threshold.

- **Scale.** Its magnitude in the regime tested, *and* the noise
  of whatever produces it -- two numbers. Numerical
  differentiation carries `eps * |f| / h` roundoff plus
  `O(h^2 f''')` truncation; an integrated quantity carries the
  integrator's tolerance divided by any step used to difference
  it. A threshold at the noise level produces phantom
  falsifications that look exactly like real ones. A ratio is
  used only where its denominator is bounded below by something
  known; where it can vanish, the bound is absolute and
  normalised by a global scale, never pointwise.
- **Exact values.** Anything the quantity equals by derivation in
  that regime. A falsifier contradicting a derived value is void
  before it runs.
- **The null reading.** What the quantity gives when the effect
  is absent; the threshold sits strictly between that and the
  prediction. Ask it of the **check** too: what does the
  criterion return if its answer is fixed by the window, the
  sampled region, or the matching rather than by the phenomenon?
  An argmax over an interval where the function is monotone
  returns the interval's edge; a norm sampled where the effect
  has no support returns zero. Each passes while measuring
  nothing, invisibly, because the number looks like a number.
- **The inference.** One sentence on what failing would
  establish, and whether anything already measured contradicts
  it.

Setup parameters are checked against the regime, not only the
criterion: domain width at the latest time, resolution at the
highest frequency, duration at the slowest process.

## The pre-run block

These four were once written in full for ten criteria in one day
that then all fired for the same reason: satisfied in form,
missed in substance. An audit is retrospective and this failure
is prospective, so the block is filled in writing **beside the
assertion, before the run**. It is literal because an unfilled
field is visibly unfilled where a missing thought is not.

```
PRE-RUN BLOCK
  quantity:      <the symbol the threshold bounds>
  noise(params): <expression in h, N, k, precision, kappa -- not a number>
  inputs:        <every constant, file and literal, with digit count;
                  and the digit count intended for the output>
  independence:  <for a cross-check: evaluation | derivation | implementation>
  external:      <width of any published interval compared against>
  null:          <the null's true value; if 0, the criterion is one-sided>
  null power:    <the null's magnitude against the signal's>
  inference:     <what failing would establish>
```

Each field exists because a specific failure passed through its
absence.

- **quantity.** The items are about *this symbol*: one criterion
  computed scale and noise for a spectral gap, then set its
  threshold on the lowest eigenvalue.
- **noise(params).** An expression, not a number. **If it
  contains a parameter the test varies, so does the threshold** --
  a residual scaling as `k^2` bounded by a `k`-independent
  constant fired at `k = 2` and `k = 5`. Where a sum is involved
  the cancellation `kappa = sum|terms| / |result|` is part of the
  expression: `1e-60` was set on an identity carrying
  `kappa = 1e19`.
- **inputs.** Every constant and literal with its digit count.
  **An input below the intended output is the binding constraint
  and no threshold is admissible until it is raised.** A
  `13f64.ln()` carrying 17 digits capped a 55-digit computation,
  invisible because it pinned the answer identically across a
  sweep, which reads as robustness.
- **independence.** A check is independent in the respect its two
  sides differ and no other. A closed form checked against
  quadrature of *the same derivation* agreed to `1e-15` while the
  construction was wrong far below that.
- **external.** A certified enclosure licenses agreement to its
  own width and nothing finer: a `2.55`-wide interval was read as
  verification while the implementation carried a `1.30` error.
- **null.** Its true value, stated. **Where it is zero the
  criterion is one-sided** -- faster convergence is stronger
  evidence for zero, and a two-sided bracket fired on a null that
  converged at `O(h^3)` instead of `O(h^2)`.
- **null power.** **If the null returns values comparable to the
  signal, no absolute criterion is admissible.** One null's jump
  was `1.1e-23` where a genuine signal was `4.5e-26`: larger, and
  correctly ranked only by a rate.

## Criterion shape

**Default to a criterion that needs no magnitude.** In order:

1. An exact value fixed by derivation -- `0`, `1`, an integer, a
   closed form, a signature, a parity label.
2. A rate criterion: a residual against itself under a change of
   parameter. `O(h^2)` truncation gives a ratio of `4` under
   `h -> h/2`; a wrong prediction gives `1`. It never needs to
   know the residual's size.
3. A quantity measured in a prior logged run.

**An absolute threshold is admissible only when the scale of that
exact quantity was measured in a prior run**, cited by its entry
in `runs/`. An estimated scale is not a measured one.

**When the scale is unknown the first run is assertion-free by
construction:** labelled a scale measurement, establishing
nothing, existing to supply the number. The falsifier is written
against its output and a second run asserts.

## When a falsifier fires

The criterion is audited before the model is, in writing. It may
be corrected once, and only when one of the four checks shows it
ill-formed: wrong scale, wrong observable, contradicted exact
value, invalid inference. Both versions stay on the record.

A threshold is never loosened after seeing the result -- the
remedy for an error larger than the threshold is a better
computation. And a criterion is not corrected twice on the same
quantity; the second failure is a result about the method.
