// Copies a study's public set into another folder, the working copy of its public repository, and nothing else:
// the list in the template's CLAUDE.md, "Public" -- README.md, LICENSE, CITATION.cff, AI-DISCLOSURE.md, claims.md,
// review/, papers/ (not their drafting files), compute/ (no build output), runs/, data/ (not data/private/) -- and the
// study's .gitignore. The folder's own files are replaced; its .git is kept, so the public repository's history holds
// only public commits.
// A run's record (a .log anywhere, or any file under runs/) has this Mac's home folder replaced by ~, so no local path
// is published.
// No working note is ever published, nor pointed to: a public file that names a path into ideas/ or an idea file stops the copy before anything is replaced, each
// line listed, to be reworded in the study; in a run's record such a path is masked instead.
//
//   node public-copy.mjs <study folder> <public folder>
//
// It prints what it copied and any file it found that names the home folder or an email address, for a person to
// look at before anything is pushed. It never pushes.

import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { dirname, join, relative } from 'node:path'

const [study, target] = process.argv.slice(2)
if (!study || !target) {
  console.error('node public-copy.mjs <study folder> <public folder>')
  process.exit(2)
}

const FILES = ['README.md', 'LICENSE', 'CITATION.cff', 'AI-DISCLOSURE.md', 'claims.md', '.gitignore']
const FOLDERS = ['review', 'papers', 'compute', 'runs', 'data']
/** Never copied, wherever they are: build output, dependencies, local state. */
const NEVER = new Set(['target', '.lake', 'node_modules', '.git', '.DS_Store', '__pycache__', '.venv'])
/** A paper's drafting files: its outline, its metadata for the app, and the renders made to check a page. */
const DRAFTING = /^papers\/[^/]+\/(outline\.md|paper\.json|.*-check\.png)$/
const never = (rel) =>
  rel.split('/').some((p) => NEVER.has(p) || p.startsWith('target-')) || rel.startsWith('data/private') || DRAFTING.test(rel)

function walk(dir, base) {
  const out = []
  for (const name of readdirSync(dir)) {
    const full = join(dir, name)
    const rel = relative(base, full)
    if (never(rel)) continue
    if (statSync(full).isDirectory()) out.push(...walk(full, base))
    else out.push(rel)
  }
  return out
}

const files = [
  ...FILES.filter((f) => existsSync(join(study, f))),
  ...FOLDERS.filter((d) => existsSync(join(study, d))).flatMap((d) => walk(join(study, d), study)),
].sort()

// Pointers into the working notes: a path into ideas/ (also an archived one), or an idea file named in words.
const IDEAS = /(^|[^\w-])ideas\/|\bidea files?\b/i
const IDEA_PATH = /(^|[^\w-])ideas\/[^\s`'")\],]*/g
const RECORD = (rel) => rel.endsWith('.log') || rel.startsWith('runs/')
const TEXT = (rel) => /\.(md|tex|bib|rs|toml|lean|py|json|log|out|txt|cff|tsv|csv)$/.test(rel) || !rel.includes('.')
const pointers = []
for (const rel of files) {
  if (RECORD(rel) || !TEXT(rel)) continue
  readFileSync(join(study, rel), 'utf8').split('\n').forEach((line, i) => {
    if (IDEAS.test(line)) pointers.push(`${rel}:${i + 1}: ${line.trim().slice(0, 140)}`)
  })
}
if (pointers.length) {
  console.error(`Not copied: ${pointers.length} line(s) point into the working notes (ideas/). Reword them in the study:`)
  for (const p of pointers) console.error(`  ${p}`)
  process.exit(1)
}

// The public folder's files are replaced; its .git stays.
mkdirSync(target, { recursive: true })
for (const name of readdirSync(target)) if (name !== '.git') rmSync(join(target, name), { recursive: true, force: true })

const home = homedir()
const EMAIL = /[A-Za-z0-9._%+-]+@(?!users\.noreply\.github\.com)[A-Za-z0-9.-]+\.[A-Za-z]{2,}/
const flagged = []
for (const rel of files) {
  const from = join(study, rel)
  const to = join(target, rel)
  mkdirSync(dirname(to), { recursive: true })
  if (RECORD(rel) && TEXT(rel))
    writeFileSync(to, readFileSync(from, 'utf8').split(home).join('~').replace(IDEA_PATH, '$1(a working note)'))
  else copyFileSync(from, to)
  if (TEXT(rel)) {
    const text = readFileSync(to, 'utf8')
    if (text.includes(home)) flagged.push(`${rel}: names the home folder`)
    const m = text.match(EMAIL)
    if (m) flagged.push(`${rel}: an email-like string, ${m[0]}`)
  }
}
console.log(`${files.length} files copied into ${target}`)
for (const f of flagged) console.log(`LOOK: ${f}`)
