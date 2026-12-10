// node --test scripts/run-detect.test.mjs
//
// Criterion, declared before the run: classify() and block-piped-run.mjs give exactly the listed answers. Null
// readings: a check that refused every command, or none, fails the cases on the other side. What failing would
// establish: a piped run could start and waste its time, or an ordinary command could be refused.

import { test } from 'node:test'
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, readdirSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { classify, teeTarget } from './run-detect.mjs'

const HERE = dirname(fileURLToPath(import.meta.url))

// [command, is a run, piped into something that cuts it]
const CASES = [
  ['cargo test --release', true, false],
  ['cargo test --release 2>&1 | tail -20', true, true],
  ['lake build 2>&1 | grep -c sorry', true, true],
  ['lake comparator --inadvisably-no-sandbox 2>&1 | tee run.txt', true, false],
  ['lake env lean Axioms.lean', true, false],
  ['echo hi && lake env lean Axioms.lean | sort | uniq -c', true, true],
  ['npm run build', true, false],
  ['pnpm test | head', true, true],
  ['grep "cargo test" notes.md', false, false],
  ['cat notes.md | grep lake', false, false],
  ["python3 -c 'print(1)'", false, false],
  ['cat <<X | lake build\nlake build | head\nX', true, false],
]

test('classify gives the listed answer for each command', () => {
  for (const [cmd, run, cut] of CASES) assert.deepEqual(classify(cmd), [run, cut], cmd)
})

// [command, the file its run's output is teed into, or null]
const TEES = [
  ['cargo test --release -- --nocapture 2>&1 | tee runs/2026-11-30-long.out', 'runs/2026-11-30-long.out'],
  ['cd compute && cargo test --release 2>&1 | tee -a ../runs/x.out', '../runs/x.out'],
  ['lake build 2>&1 | tee build.txt', 'build.txt'],
  ['cargo test --release', null],
  ['cat notes.md | tee copy.md', null],
]

test('teeTarget finds the file a run is teed into, and only after a run', () => {
  for (const [cmd, file] of TEES) assert.equal(teeTarget(cmd), file, cmd)
})

test('run-log: a background run teed into runs/ points to its file; one without a tee keeps the warning', () => {
  const root = mkdtempSync(join(tmpdir(), 'run-log-test-'))
  const log = (command) =>
    execFileSync('node', [join(HERE, 'run-log.mjs')], {
      input: JSON.stringify({ hook_event_name: 'PostToolUse', tool_name: 'Bash', cwd: root, tool_input: { command, run_in_background: true }, tool_response: { stdout: '' } }),
      encoding: 'utf8',
      env: { ...process.env, CLAUDE_PROJECT_DIR: root },
    })
  log('cargo test --release 2>&1 | tee runs/2026-11-30-long.out')
  log('cargo test --release 2>&1')
  const text = readFileSync(join(root, 'runs', readdirSync(join(root, 'runs')).find((f) => f.endsWith('.log'))), 'utf8')
  const entries = text.split('='.repeat(72)).filter((e) => e.trim())
  assert.match(entries[0], /BACKGROUND, OUTPUT TO FILE: .*runs\/2026-11-30-long\.out/)
  assert.match(entries[1], /BACKGROUND: started in the background; its output is not in this entry/)
})

test('block-piped-run refuses exactly the piped runs', () => {
  for (const [cmd, run, cut] of CASES) {
    const out = execFileSync('node', [join(HERE, 'block-piped-run.mjs')], {
      input: JSON.stringify({ hook_event_name: 'PreToolUse', tool_name: 'Bash', tool_input: { command: cmd } }),
      encoding: 'utf8',
    })
    const refused = out.includes('"permissionDecision":"deny"')
    assert.equal(refused, run && cut, cmd)
  }
})
