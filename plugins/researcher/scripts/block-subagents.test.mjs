// node --test plugins/researcher/scripts/block-subagents.test.mjs
//
// Criterion, declared before the run: with the study's siege switch on (.claude/siege says `on`), the hook allows
// exactly siege's three agents (bare or under math-proof:) on the Agent and Task tools, and refuses everything else:
// other sub-agent types, a missing type, any Workflow call, and a look-alike name. With the switch off, missing, or
// saying anything but `on`, it refuses siege's agents too. Null reading: a hook that allowed everything, or refused
// everything, or ignored the switch, fails cases on both sides.

import { test } from 'node:test'
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { mkdtempSync, mkdirSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

const HOOK = fileURLToPath(new URL('./block-subagents.mjs', import.meta.url))
/** A study folder whose .claude/siege holds `state` (null: no file). */
function study(state) {
  const dir = mkdtempSync(join(tmpdir(), 'siege-'))
  mkdirSync(join(dir, '.claude'))
  if (state !== null) writeFileSync(join(dir, '.claude', 'siege'), state)
  return dir
}
const ON = study('on\n')
const run = (call, root = ON) =>
  execFileSync('node', [HOOK], { input: JSON.stringify(call), encoding: 'utf8', env: { ...process.env, CLAUDE_PROJECT_DIR: root } })
const denied = (out) => out.includes('"permissionDecision":"deny"')

const CASES = [
  ['siege judge, scoped', { tool_name: 'Agent', tool_input: { subagent_type: 'math-proof:math-proof-judge' } }, false],
  ['siege worker, bare', { tool_name: 'Agent', tool_input: { subagent_type: 'math-proof-worker' } }, false],
  ['siege deep worker, Task tool', { tool_name: 'Task', tool_input: { subagent_type: 'math-proof:math-proof-worker-deep' } }, false],
  ['a general-purpose sub-agent', { tool_name: 'Agent', tool_input: { subagent_type: 'general-purpose' } }, true],
  ['no type given', { tool_name: 'Agent', tool_input: {} }, true],
  ['a look-alike name', { tool_name: 'Agent', tool_input: { subagent_type: 'math-proof-worker-deeper' } }, true],
  ['another plugin under a siege name', { tool_name: 'Agent', tool_input: { subagent_type: 'other:math-proof-judge' } }, true],
  ['a workflow', { tool_name: 'Workflow', tool_input: { subagent_type: 'math-proof-judge' } }, true],
]

test('the sub-agent hook allows siege and refuses the rest, with the switch on', () => {
  for (const [name, call, refuse] of CASES) assert.equal(denied(run(call)), refuse, name)
})

test('with the switch off, missing or anything but on, siege is refused too', () => {
  const judge = { tool_name: 'Agent', tool_input: { subagent_type: 'math-proof:math-proof-judge' } }
  for (const [name, state] of [['off', 'off\n'], ['missing', null], ['empty', ''], ['something else', 'yes\n']]) {
    assert.equal(denied(run(judge, study(state))), true, name)
  }
  assert.equal(denied(run(judge, study(' ON \n'))), false, 'on, in capitals with spaces')
})
