// PreToolUse (Bash): refuses a run whose output is piped into something that
// cuts it (head, tail, grep and the others in run-detect.mjs). run-log.mjs
// logs runs after they finish, and stamps a piped one TRUNCATED, so it can
// never be cited; refusing it before it starts saves the minutes a long
// build or comparator run takes. Piping through tee is allowed: it passes the
// output on whole.

import { deny, input } from './lib.mjs'
import { classify } from './run-detect.mjs'

const REASON =
  'This is a run (a test, build, check or Lean command), and its output is piped into something that cuts it, so the run log would mark it TRUNCATED and it could not be cited. Run it without the pipe: its whole output goes to runs/. Then read the lines you need from the log (for example, grep the day\'s file in runs/).'

const data = input()
const [run, truncated] = classify(String(data?.tool_input?.command ?? ''))
if (run && truncated) deny(REASON)
