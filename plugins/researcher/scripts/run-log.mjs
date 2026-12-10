// PostToolUse and PostToolUseFailure (Bash): appends test, typecheck, build
// and lint runs, with their whole output, to runs/YYYY-MM-DD.log in the
// project. A run is:
//   - cargo test, run, bench, build or check, or a cargo tool's own build
//     or check (`cargo tauri build`);
//   - a package script that checks or builds: pnpm, npm, yarn or bun
//     [options] [run] <script>, the script test, typecheck, build, lint or
//     check, or a name starting with one ("test:unit"); or a script that
//     runs a tool, given one of those as its first word (`npm run tauri
//     build`, `npx vite build`: Tauri's own build, missed before, 2026-10-28);
//   - a checker itself, directly or through npx, bunx, pnpm exec or pnpm
//     dlx: tsc, vitest, jest, playwright, eslint, pytest;
//   - node --test.
// The discipline says no result is claimed before its output is seen; a
// later session cannot tell a seen result from a claimed one without a
// record. This makes the record.
//
// What it gets right:
//   1. Only a command that runs one counts: heredoc bodies and quoted
//      strings are taken out, and a part of the line counts only when a
//      runner is what it invokes -- not a grep for "cargo test".
//   2. Output piped through head, tail or grep before it reaches the log is
//      a fragment; the entry says so.
//   3. A run that fails arrives as PostToolUseFailure; it is logged too,
//      marked as failed.
//   4. Truncation is judged on the pipe the run feeds, not the whole line.
//   5. Claude Code hands a hook at most about 30,000 characters of a command's output, cutting the rest without a
//      mark (seen 2026-11-28: an entry of 30,315 characters ending mid-line). An entry that long is stamped CUT, with
//      the result's field names, so a fragment is never read as a whole run. A test that prints more writes its rows
//      to a file in data/derived/ and prints a summary and the file's checksum.
//   6. The home folder, which holds the account's name, is written as ~ in every entry: the log is public in a study's
//      repository, and a path with the name in it is refused at commit.
//   7. A run started in the background reaches this hook before it has output; its entry says so, so a background run
//      is never cited from here as if its output had been logged.
// Silent; never stops work.

import { appendFileSync, mkdirSync } from 'node:fs'
import { homedir } from 'node:os'
import { join } from 'node:path'
import { input, ROOT } from './lib.mjs'
import { classify, teeTarget } from './run-detect.mjs'

/** Output this long has reached Claude Code's limit on what it passes a hook, and was cut. */
const HOOK_OUTPUT_LIMIT = 29_000

/** The home folder as ~, wherever it starts a path. */
const HOME = homedir()
const AT_HOME = HOME ? new RegExp(HOME.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '(?=/|$|[\\s"\'`:;,)\\]])', 'gm') : null
const tilde = (text) => (AT_HOME ? text.replace(AT_HOME, '~') : text)

/** A Bash result's text: an object of stdout and stderr, or a string. */
function textOf(r) {
  if (typeof r === 'string') return r
  if (!r || typeof r !== 'object') return ''
  const parts = []
  const out = ['stdout', 'output', 'content'].map((k) => r[k]).find((v) => typeof v === 'string' && v)
  if (out) parts.push(out)
  if (typeof r.stderr === 'string' && r.stderr.trim()) parts.push('[stderr]\n' + r.stderr)
  if (r.interrupted) parts.push('[interrupted before completion]')
  return parts.join('\n')
}

const data = input()
const command = String(data?.tool_input?.command ?? '')
const [run, truncated] = classify(command)
if (data && run) {
  const event = String(data.hook_event_name ?? 'PostToolUse')
  let body = textOf(data.tool_response)
  if (event !== 'PostToolUse') {
    // A failure's fields are taken wherever output could be.
    body = [body, ...['error', 'tool_error', 'output'].map((k) => textOf(data[k]))].filter((p) => p && p.trim()).join('\n')
    if (!body.trim()) body = `(no output field found; payload keys: ${Object.keys(data).sort().join(', ')})`
  }
  const now = new Date()
  const pad = (n) => String(n).padStart(2, '0')
  const day = `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`
  const header = ['='.repeat(72), `${day}T${pad(now.getHours())}:${pad(now.getMinutes())}:${pad(now.getSeconds())}`, `cwd: ${data.cwd ?? ROOT}`]
  if (event !== 'PostToolUse') header.push(`EXIT NON-ZERO (${event}): the command failed. For a test run this is a failed assertion or a build error; read the output below to tell which.`)
  if (data?.tool_input?.run_in_background) {
    // A run longer than Claude Code's foreground limit (10 minutes) has to go to the background. Teed whole into a
    // file under runs/, its output is kept there as it runs; that file is its record once the run has ended.
    const tee = teeTarget(command)
    if (tee && /(^|\/)runs\//.test(tee) && !truncated) {
      header.push(`BACKGROUND, OUTPUT TO FILE: started in the background; its whole output is being written to ${tee}. That file is the run's record once the run has ended: cite it, with this entry for the command.`)
    } else {
      header.push('BACKGROUND: started in the background; its output is not in this entry. Run it again in the foreground, or in the background with its output teed whole into a file under runs/ (2>&1 | tee runs/<date>-<label>.out), before citing any result from it.')
    }
  }
  if (truncated) header.push('TRUNCATED: output was piped before it reached the log. This entry is a fragment, not a record of the run. Run it again without the pipe before citing any result from it.')
  if (body.length >= HOOK_OUTPUT_LIMIT) {
    const fields = data.tool_response && typeof data.tool_response === 'object' ? Object.keys(data.tool_response).sort().join(', ') : typeof data.tool_response
    header.push(`CUT: the output reached Claude Code's limit on what it passes to this logger (about 30,000 characters) and the rest is missing. This entry is a fragment. Have the test write its rows to a file in data/derived/ and print a summary and the file's checksum, then run it again. Result fields: ${fields}.`)
  }
  const entry = [...header, '$ ' + command.replaceAll('\n', '\n  '), '-'.repeat(72), body.trim() ? body : '(no output captured)', '']
  try {
    mkdirSync(join(ROOT, 'runs'), { recursive: true })
    appendFileSync(join(ROOT, 'runs', `${day}.log`), tilde(entry.join('\n')) + '\n')
  } catch {
    // A log that cannot be written never stops the work.
  }
}
