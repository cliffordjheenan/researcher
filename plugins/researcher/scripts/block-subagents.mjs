// PreToolUse (Agent, Task, Workflow): refuses subagents and workflows, with one exception. The work is done in the
// session itself, where the person sees it, and is not handed to other agents. A PreToolUse hook matches any tool
// name, Agent and Workflow among them, and refuses a call with permissionDecision "deny"
// (code.claude.com/docs/en/hooks.md, PreToolUse); Task is the Agent tool's name before Claude Code 2.1.63
// (code.claude.com/docs/en/sub-agents.md).
//
// The exception: the three sub-agents of
// Anthropic's math-proof plugin, which its siege skill launches -- the judge, the worker and the deep worker
// (github.com/anthropics/claude-plugins-official, plugins/math-proof/agents/, read 2026-11-30). They are allowed under
// their plugin-scoped names and their bare names, as siege itself chooses between the two. Any other sub-agent, and
// every workflow, is still refused.
//
// The switch (2026-12-02): siege's agents are let through only while the study's `.claude/siege` file says `on`.
// It ships saying `off`, and a missing file is off, so a siege cannot start by accident. The author switches it on for
// one siege, in the study's terminal (`! echo on > .claude/siege`); the session writes `off` when the siege ends.

import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { deny, input, ROOT } from './lib.mjs'

export const SIEGE_AGENTS = ['math-proof-judge', 'math-proof-worker', 'math-proof-worker-deep']

/** Whether a sub-agent type is one of siege's own. */
export function isSiegeAgent(type) {
  if (typeof type !== 'string') return false
  const bare = type.startsWith('math-proof:') ? type.slice('math-proof:'.length) : type
  return SIEGE_AGENTS.includes(bare)
}

/** Whether the study's siege switch is on: its .claude/siege file says `on`. */
export function siegeOn(root = ROOT) {
  try {
    return readFileSync(join(root, '.claude', 'siege'), 'utf8').trim().toLowerCase() === 'on'
  } catch {
    return false
  }
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const call = input()
  const tool = call?.tool_name
  if ((tool === 'Agent' || tool === 'Task') && isSiegeAgent(call?.tool_input?.subagent_type)) {
    if (siegeOn()) process.exit(0)
    deny("Siege is switched off in this study (.claude/siege says off, or is missing). Tell the author the siege's expected size and ask for their go; they switch it on in this study's terminal with: ! echo on > .claude/siege")
  }
  deny("Subagents and workflows are not used here, except math-proof's siege agents while the study's siege switch is on. Do the work in this session, with your own tools.")
}
