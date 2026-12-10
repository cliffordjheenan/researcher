// What counts as a run, and whether its output is piped into something that
// cuts it. Shared by run-log.mjs, which logs runs after they finish, and
// block-piped-run.mjs, which refuses a piped run before it starts. A run is:
//   - cargo test, run, bench, build or check, or a cargo tool's own build
//     or check (`cargo tauri build`);
//   - a package script that checks or builds: pnpm, npm, yarn or bun
//     [options] [run] <script>, the script test, typecheck, build, lint or
//     check, or a name starting with one ("test:unit"); or a script that
//     runs a tool, given one of those as its first word;
//   - a checker itself, directly or through npx, bunx, pnpm exec or pnpm
//     dlx: tsc, vitest, jest, playwright, eslint, pytest, Rscript, julia,
//     lake;
//   - node --test.
// Only a command that runs one counts: heredoc bodies and quoted strings are
// taken out, and a part of the line counts only when a runner is what it
// invokes -- not a grep for "cargo test". Truncation is judged on the pipe
// the run feeds, not the whole line.

const SUBCOMMANDS = ['test', 'run', 'bench', 'build', 'check']
const SCRIPTS = ['test', 'typecheck', 'build', 'lint', 'check']
const TOOLS = ['tsc', 'vitest', 'jest', 'playwright', 'eslint', 'pytest', 'Rscript', 'julia', 'lake']
const MANAGERS = ['pnpm', 'npm', 'yarn', 'bun']
const VALUE_OPTIONS = ['--filter', '-F', '-C', '--dir', '--prefix', '--workspace', '-w', '--cwd']
const TRUNCATORS = ['head', 'tail', 'grep', 'sed', 'awk', 'cut', 'wc', 'tr', 'sort', 'uniq', 'jq', 'rg']
const HEREDOC = /<<-?\s*(['"]?)([A-Za-z_][A-Za-z0-9_]*)\1/
const ENV_ASSIGN = /^[A-Za-z_][A-Za-z0-9_]*=\S*$/
const QUOTED = /'[^']*'|"(?:\\.|[^"\\])*"/gs

/** The command without its heredoc bodies: their contents are data. */
function stripHeredocs(command) {
  const lines = command.split('\n')
  const out = []
  for (let i = 0; i < lines.length; ) {
    const line = lines[i++]
    out.push(line)
    const m = HEREDOC.exec(line)
    if (!m) continue
    while (i < lines.length && lines[i].trim() !== m[2]) i++
    i++
  }
  return out.join('\n')
}

const commands = (c) => c.split(/\|\||&&|[;\n]/).map((s) => s.trim()).filter(Boolean)
const stages = (c) => c.split('|').map((s) => s.trim()).filter(Boolean)

/** The words of a part of the line, past variable settings and wrappers. */
function words(segment) {
  const toks = segment.split(/\s+/).filter(Boolean)
  while (toks.length && (ENV_ASSIGN.test(toks[0]) || ['env', 'time', 'nice', 'exec'].includes(toks[0]))) toks.shift()
  return toks
}

const isScript = (n) => SCRIPTS.some((s) => n === s || n.startsWith(s + ':'))

function isRun(toks) {
  if (!toks.length) return false
  const head = toks[0].split('/').pop()
  if (head === 'cargo') return toks.length >= 2 && (SUBCOMMANDS.includes(toks[1]) || (toks.length >= 3 && isScript(toks[2])))
  if (TOOLS.includes(head)) return true
  if (head === 'node') return toks.includes('--test')
  if (head === 'npx' || head === 'bunx') {
    const rest = toks.slice(1).filter((t) => !t.startsWith('-'))
    return rest.length > 0 && (TOOLS.includes(rest[0].split('@')[0]) || (rest.length >= 2 && isScript(rest[1])))
  }
  if (MANAGERS.includes(head)) {
    const rest = []
    for (let i = 1; i < toks.length; i++) {
      if (VALUE_OPTIONS.includes(toks[i])) i++
      else if (!toks[i].startsWith('-')) rest.push(toks[i])
    }
    if (!rest.length) return false
    if (head === 'pnpm' && (rest[0] === 'exec' || rest[0] === 'dlx')) return rest.length >= 2 && TOOLS.includes(rest[1].split('@')[0])
    if (rest[0] === 'test' || rest[0] === 't') return true
    if (rest[0] === 'run') return rest.length >= 2 && (isScript(rest[1]) || (rest.length >= 3 && isScript(rest[2])))
    // pnpm, yarn and bun run a script by its bare name; npm does not.
    return head !== 'npm' && (isScript(rest[0]) || (rest.length >= 2 && isScript(rest[1])))
  }
  return false
}

/** The file a run's output is teed into (the first file argument of a tee stage after the run), or null. A
 *  background run teed into a file under runs/ leaves its whole output there, which is then its record. */
export function teeTarget(command) {
  const cleaned = stripHeredocs(command)
  for (const cmd of commands(cleaned)) {
    const segs = stages(cmd)
    for (let i = 0; i < segs.length; i++) {
      if (!isRun(words(segs[i].replace(QUOTED, "''")))) continue
      for (const s of segs.slice(i + 1)) {
        const w = words(s)
        if (w[0] === 'tee') return w.slice(1).find((t) => !t.startsWith('-'))?.replace(/^['"]|['"]$/g, '') ?? null
      }
      return null
    }
  }
  return null
}

/** [is a run, its output piped into something that cuts it]. */
export function classify(command) {
  const cleaned = stripHeredocs(command).replace(QUOTED, "''")
  for (const cmd of commands(cleaned)) {
    const segs = stages(cmd)
    for (let i = 0; i < segs.length; i++) {
      if (isRun(words(segs[i]))) return [true, segs.slice(i + 1).some((s) => TRUNCATORS.includes(words(s)[0]))]
    }
  }
  return [false, false]
}
