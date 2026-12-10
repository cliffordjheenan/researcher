// Copies the public part of each study in studies.json into public/study-data/<slug>/, for the studies pages:
// its papers (PDF, LaTeX source, references, figure scripts and data), its code (crates and Lean sources, no build
// output), its run logs, its derived data, its claims and referee checks, and its README, licences, citation file and
// AI statement, with an index.json the pages read (the question, the papers, the claims and the file tree). Nothing
// else of a study is copied: not its ideas, sources, handoff, journals or settings.
// Run logs have this Mac's home folder replaced by ~, so no local path is published.
//
//   node scripts/studies.mjs        (run by `npm run dev` and `npm run build` before the site starts or is built)
//
// Where a study is read from, per its entry in studies.json:
//   - its `folder`, when the folder exists (your own computer): every study, shown or not, so a study can be seen
//     here before it is public;
//   - otherwise (a build on Vercel) the release `ref` of its GitHub repository `repo`, downloaded as GitHub's archive
//     of that tag (codeload.github.com/<repo>/tar.gz/<ref>), only when `shown` is true. A shown study whose release
//     cannot be downloaded stops the build, so the site never goes out without it. A study not shown is left out.
// STUDIES_FROM=github makes your computer read as Vercel does, to check a build before it is pushed.
// A private repository is read with STUDIES_GITHUB_TOKEN, a fine-grained GitHub token that can only read the
// contents of the studies' repositories, kept as a secret in Vercel's settings; it is sent to GitHub's API only.
// A repository is made public when the study is published; until then nothing of it reaches the site.

import { execFileSync } from 'node:child_process'
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs'
import { homedir, tmpdir } from 'node:os'
import { dirname, join, relative } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
// Not public/studies/: a folder there would be served at /studies in place of the studies page (Vercel serves a
// folder's index.json at the folder's address).
const out = join(root, 'public', 'study-data')
const studies = JSON.parse(readFileSync(join(root, 'studies.json'), 'utf8'))

/** Build output, dependencies and local state: never copied. */
const NEVER = new Set(['target', 'target-phase2', '.lake', 'node_modules', '.git', '.DS_Store'])

/** Which files of a study are public, by their path from the study's folder. */
function isPublic(rel, listed) {
  const parts = rel.split('/')
  if (parts.some((p) => NEVER.has(p) || p.startsWith('.'))) return false
  const name = parts.at(-1)
  if (rel === 'claims.md' || /^(README\.md|AI-DISCLOSURE\.md|CITATION\.cff|LICENSE.*)$/.test(rel)) return true
  if (parts[0] === 'runs') return name.endsWith('.log') || name === 'README.md'
  if (parts[0] === 'review') return name.endsWith('.md')
  if (parts[0] === 'data') return rel === 'data/README.md' || parts[1] === 'derived'
  if (parts[0] === 'papers' && parts.length === 2) return name === 'README.md' || name === 'LICENSE.md'
  if (parts[0] === 'compute') return /\.(rs|toml|lock|lean|json|md)$/.test(name) || name === 'lean-toolchain'
  if (parts[0] === 'papers' && parts.length === 3 && listed.has(parts[1])) {
    return /^(paper\.(pdf|tex)|paper-macmillan\.pdf|refs\.bib|fig[^/]*\.(py|pdf|csv|txt))$/.test(name) && !/-check\./.test(name)
  }
  return false
}

function walk(dir, base = dir) {
  return readdirSync(dir).flatMap((name) => {
    const p = join(dir, name)
    if (NEVER.has(name)) return []
    return statSync(p).isDirectory() ? walk(p, base) : [relative(base, p)]
  })
}

/** The files as a tree: folders first, each in name order, as Researcher shows a study. */
function treeOf(name, paths) {
  const top = { name, path: '', children: [] }
  for (const rel of paths) {
    let node = top
    rel.split('/').forEach((part, i, all) => {
      const path = all.slice(0, i + 1).join('/')
      let next = node.children.find((c) => c.name === part)
      if (!next) node.children.push((next = i < all.length - 1 ? { name: part, path, children: [] } : { name: part, path }))
      node = next
    })
  }
  const order = (n) => {
    if (!n.children) return
    n.children.sort((a, b) => (!!b.children - !!a.children) || a.name.localeCompare(b.name))
    n.children.forEach(order)
  }
  order(top)
  return top
}

/** The question, from the study's CLAUDE.md. */
/** The study's question: CLAUDE.md's "The question" in a folder on this Mac; in a published repository, which holds
 *  no CLAUDE.md, README.md's first paragraph after its title. */
function questionOf(src) {
  const claude = join(src, 'CLAUDE.md')
  const m = existsSync(claude) && readFileSync(claude, 'utf8').match(/## The question\n\n([\s\S]*?)\n\n## /)
  if (m) return m[1].trim()
  const readme = join(src, 'README.md')
  const r = existsSync(readme) && readFileSync(readme, 'utf8').match(/^# .*\n\n([\s\S]*?)\n\n/)
  return r ? r[1].replace(/\s+/g, ' ').trim() : ''
}

/** The study's DOI, as its CITATION.cff gives it (`doi: 10.5281/zenodo....`), or '' when it has none yet. */
function doiOf(src) {
  const f = join(src, 'CITATION.cff')
  const m = existsSync(f) && readFileSync(f, 'utf8').match(/^doi:\s*"?([^"\s]+)"?\s*$/m)
  return m ? m[1] : ''
}

/** A study's release from GitHub, unpacked into a new folder of the system's temporary space; its path. */
async function release(repo, ref) {
  const token = process.env.STUDIES_GITHUB_TOKEN
  const url = token
    ? `https://api.github.com/repos/${repo}/tarball/${encodeURIComponent(ref)}`
    : `https://codeload.github.com/${repo}/tar.gz/${encodeURIComponent(ref)}`
  const headers = token ? { Authorization: `Bearer ${token}`, Accept: 'application/vnd.github+json', 'X-GitHub-Api-Version': '2022-11-28' } : {}
  const res = await fetch(url, { headers })
  if (!res.ok) throw new Error(`${repo}@${ref}: ${res.status} from ${url}`)
  const dir = mkdtempSync(join(tmpdir(), 'study-'))
  const archive = join(dir, 'release.tar.gz')
  writeFileSync(archive, Buffer.from(await res.arrayBuffer()))
  execFileSync('tar', ['-xzf', archive, '-C', dir, '--strip-components', '1'])
  rmSync(archive)
  return dir
}

/** Where to read a study from, or null when it is left out of this build. */
async function sourceOf(s) {
  const folder = s.folder?.replace(/^~/, home)
  if (process.env.STUDIES_FROM !== 'github' && folder && existsSync(folder)) return folder
  if (!s.shown) return null
  if (!s.repo || !s.ref) throw new Error(`${s.slug} is shown but names no repo and ref in studies.json`)
  return release(s.repo, s.ref)
}

/** The files a claim's evidence names, in backticks, that are among the study's published files. */
function evidenceOf(block, published) {
  const field = block.match(/^- Evidence:([\s\S]*?)(?=^- [A-Z]|(?![\s\S]))/m)?.[1] ?? ''
  const named = [...field.matchAll(/`([^`\s]+\.[a-z]+)`/g)].map((m) => m[1].replace(/^\.\//, ''))
  return [...new Set(named.filter((p) => published.has(p)))]
}

/** Each claim in claims.md: its number, statement, status, whether its statement is accepted, and its evidence's
 *  files. */
function claimsOf(src, published) {
  const f = join(src, 'claims.md')
  if (!existsSync(f)) return []
  return readFileSync(f, 'utf8')
    .split(/\n(?=## C\d+ -- )/)
    .filter((b) => b.startsWith('## C'))
    .map((b) => {
      const [, id, statement] = b.match(/^## (C\d+) -- (.*)/)
      const status = (b.match(/^- Status: (.*)$/m)?.[1] ?? '').trim()
      const accepted = /^- Statement accepted: (?!not yet)/m.test(b)
      return { id, statement, status, accepted, evidence: evidenceOf(b, published) }
    })
}

/** Each paper the study lists, in its order: its folder, title and date, from its LaTeX source; and its Macmillan
 *  edition (paper-macmillan.pdf, set with Researcher's macmillan skill), where it has one, shown beside it. */
function papersOf(src, listed) {
  const dir = join(src, 'papers')
  return listed
    .filter((n) => existsSync(join(dir, n, 'paper.pdf')))
    .map((n) => {
      const tex = existsSync(join(dir, n, 'paper.tex')) ? readFileSync(join(dir, n, 'paper.tex'), 'utf8') : ''
      // LaTeX's dashes as the characters they print: --- an em dash, -- an en dash.
      const title = tex.match(/\\title\{([^}]*)\}/)?.[1]?.replace(/\s+/g, ' ').trim().replace(/---/g, '—').replace(/--/g, '–') ?? n
      const date = tex.match(/\\date\{([^}]*)\}/)?.[1]?.trim() ?? ''
      const edition = existsSync(join(dir, n, 'paper-macmillan.pdf')) ? `papers/${n}/paper-macmillan.pdf` : undefined
      return { folder: n, title, date, pdf: `papers/${n}/paper.pdf`, edition }
    })
}

const home = homedir()
// A run log's home folder replaced by ~, and any path into a study's working notes (ideas/) masked, as Researcher's
// public-copy.mjs does: no working note is ever published or pointed to.
const stripped = (text) => text.split(home).join('~').replace(/(^|[^\w-])ideas\/[^\s`'")\],]*/g, '$1(a working note)')

rmSync(out, { recursive: true, force: true })
mkdirSync(out, { recursive: true })
const index = []
for (const s of studies) {
  const src = await sourceOf(s)
  if (!src) {
    console.log(`${s.slug}: not shown, left out`)
    continue
  }
  const listed = new Set(s.papers ?? [])
  // Paths the study lists as not its own (set aside, or a stray note): left out, each with everything under it.
  const leftOut = (rel) => (s.leaveOut ?? []).some((p) => rel === p || rel.startsWith(`${p}/`))
  const files = walk(src)
    .filter((rel) => isPublic(rel, listed) && !leftOut(rel))
    .sort()
  const dest = join(out, s.slug, 'files')
  for (const rel of files) {
    const to = join(dest, rel)
    mkdirSync(dirname(to), { recursive: true })
    if (rel.endsWith('.log')) writeFileSync(to, stripped(readFileSync(join(src, rel), 'utf8')))
    else copyFileSync(join(src, rel), to)
  }
  const study = {
    slug: s.slug,
    title: s.title,
    question: questionOf(src),
    doi: doiOf(src),
    // The repository's address only once it is public: a private one shows a visitor GitHub's "not found".
    repository: s.repoPublic && s.repo ? `https://github.com/${s.repo}` : '',
    papers: papersOf(src, s.papers ?? []),
    claims: claimsOf(src, new Set(files)),
    tree: treeOf(s.slug, files),
  }
  writeFileSync(join(out, s.slug, 'index.json'), JSON.stringify(study))
  index.push({ slug: s.slug, title: s.title, question: study.question, papers: study.papers.length, claims: study.claims.length })
  console.log(`${s.slug}: ${files.length} files, ${study.papers.length} papers, ${study.claims.length} claims`)
}
writeFileSync(join(out, 'index.json'), JSON.stringify(index))
