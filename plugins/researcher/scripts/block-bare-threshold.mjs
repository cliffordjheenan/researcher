// PreToolUse (Write, Edit): two mechanical checks on Rust test code under any `crates/` folder. A hook judges form,
// never correctness. Both checks come from criterion failures in the research programme this was first written for:
// ten criteria fired in one day, and these two shapes account for five of them.
//
// 1. A bare threshold: an `assert!`, `assert_eq!`, `assert_ne!` or `debug_assert!` comparing against a magnitude --
//    a float in exponent notation, or a plain decimal below 1e-2 -- in a file with no `PRE-RUN BLOCK`. A rate
//    criterion (a plain O(1) decimal, such as `ratio >= 3.0`) is the preferred shape and passes. Filling the block
//    once in the file lifts the check for the whole file: the point is to make the thinking happen, not to demand a
//    particular number. The block's fields: rules/falsifier.md in the study, section "The pre-run block".
//
// 2. A transcendental evaluated in f64 -- `13f64.ln()`, `(q as f64).sqrt()` -- in a file that also uses
//    `Float::with_val`. In a high-precision path that caps the result at about 17 digits, and it hides: a constant
//    pins the answer identically across a sweep, which reads as robustness rather than as a defect.
//
// The resulting file is checked where it can be: an Edit adding an assertion to a file that already carries the block
// is allowed.

import { existsSync, readFileSync } from 'node:fs'
import { deny, input } from './lib.mjs'

const MARKER = 'PRE-RUN BLOCK'
const FLOAT = String.raw`\d+(?:\.\d+)?(?:[eE][+-]?\d+)?`
const BARE = new RegExp(String.raw`\b(?:debug_)?assert(?:_eq|_ne)?!\s*\([^;]{0,400}?(?:<=|>=|<|>)\s*-?` + FLOAT + String.raw`\b`, 'gs')
const MAG = new RegExp(String.raw`(?:<=|>=|<|>)\s*-?(` + FLOAT + ')', 'g')
const TRIG = '(?:ln|log|log10|log2|sqrt|exp|powf|powi|sin|cos|tan|asin|acos|atan)'
const F64_TRANSCENDENTAL = new RegExp(String.raw`(?:\d(?:\.\d+)?f64\s*\.\s*` + TRIG + String.raw`\b|as\s+f64\s*\)\s*\.\s*` + TRIG + String.raw`\b)`)

const REASON_BARE =
  'This asserts against a bare magnitude and the file carries no PRE-RUN BLOCK. Ten criteria set this way once fired in one day for the same reason: the threshold bounded a quantity whose scale, or whose noise as a function of the test\'s own parameters, was never computed. Prefer a criterion that needs no magnitude -- comparison against an exact value, or a rate criterion comparing a residual against itself under a change of parameter. If an absolute threshold is right, fill the block beside it: quantity, noise(params), inputs, independence, external, null, null power, inference. See the study\'s .claude/rules/falsifier.md, "The pre-run block".'
const REASON_F64 =
  'A transcendental evaluated in f64 in a file that also uses Float::with_val. That caps the whole computation at about 17 digits and hides, because a constant pins the answer identically across a sweep, which reads as robustness. Compute it at working precision instead -- Float::with_val(prec, 13u32).ln() rather than 13f64.ln().'

/** A comparison against an exponent-notation float, or a plain decimal below 1e-2. */
function magnitude(text) {
  for (const m of text.matchAll(MAG)) {
    const lit = m[1]
    if (/[eE]/.test(lit)) return true
    if (Math.abs(Number(lit)) < 1e-2) return true
  }
  return false
}

const data = input()
const ti = data?.tool_input ?? {}
const path = String(ti.file_path ?? '').replaceAll('\\', '/')
if (path.includes('/crates/') && path.endsWith('.rs')) {
  const incoming = ['content', 'new_string', 'new_str'].map((k) => String(ti[k] ?? '')).join(' ')
  let existing = ''
  if (existsSync(path)) {
    try {
      existing = readFileSync(path, 'utf8')
    } catch {
      existing = ''
    }
  }
  // A Write replaces the file, so only what it writes counts; an Edit adds to what is there.
  const whole = ti.content != null ? incoming : existing + '\n' + incoming
  if (F64_TRANSCENDENTAL.test(incoming) && whole.includes('Float::with_val')) deny(REASON_F64)
  if (!whole.includes(MARKER)) for (const m of incoming.matchAll(BARE)) if (magnitude(m[0])) deny(REASON_BARE)
}
