// Makes a new study from the plugin's template: copies template/ into a folder, leaving out compute/ when the study
// will not compute. Refuses a folder that already holds anything but a .git or .claude folder, so nothing is
// overwritten; a .claude folder is allowed because installing the plugin for a folder writes its settings there, and
// the template's settings, which switch the plugin on for the study, take their place.
//
//   node <plugin>/scripts/new-study.mjs <folder> [--no-compute]
//
// Prints each file it wrote. The init skill fills in the study's name and question afterwards.

import { cpSync, existsSync, mkdirSync, readdirSync } from 'node:fs'
import { dirname, join, relative, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const args = process.argv.slice(2)
const target = args.find((a) => !a.startsWith('--'))
if (!target) {
  console.error('Usage: new-study.mjs <folder> [--no-compute]')
  process.exit(2)
}
const dest = resolve(target)
const TEMPLATE = join(dirname(fileURLToPath(import.meta.url)), '..', 'template')
const compute = !args.includes('--no-compute')

if (existsSync(dest)) {
  const there = readdirSync(dest).filter((n) => n !== '.git' && n !== '.claude' && n !== '.DS_Store')
  if (there.length) {
    console.error(`Not made: ${dest} already holds ${there.length} item(s) (${there.slice(0, 5).join(', ')}). Choose an empty folder.`)
    process.exit(1)
  }
} else mkdirSync(dest, { recursive: true })

const written = []
cpSync(TEMPLATE, dest, {
  recursive: true,
  filter: (src) => {
    const rel = relative(TEMPLATE, src)
    if (!compute && (rel === 'compute' || rel.startsWith('compute/'))) return false
    if (rel.split('/').some((p) => p === 'target' || p === '.lake' || p === 'node_modules')) return false
    return true
  },
})
const walk = (d) => {
  for (const n of readdirSync(d, { withFileTypes: true })) {
    const p = join(d, n.name)
    if (n.isDirectory()) walk(p)
    else written.push(relative(dest, p))
  }
}
walk(dest)
console.log(`Made a study in ${dest}${compute ? '' : ' (no compute/)'}:\n` + written.sort().map((w) => '  ' + w).join('\n'))
