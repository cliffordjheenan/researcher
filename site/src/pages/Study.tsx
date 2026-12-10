import { useState } from 'react'
import { useParams, useSearchParams } from 'react-router'
import { Badge } from 'thriftyui/badge'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from 'thriftyui/table'
import { Heading, Link as TextLink, Text } from 'thriftyui/typography'
import { FileTree } from '../components/study/FileTree'
import { FileView } from '../components/study/FileView'
import { fileUrl, statusWord, useStudy, type Claim } from '../content/studies'
import { useMeta } from '../meta'
import { NotFound } from './NotFound'

// A study: its question, its papers and its claims, then its files as
// Researcher shows them, without its Claude column -- the tree at the left,
// the picked file beside it; on a phone, the tree above the file. The picked
// file is in the address (?file=), so a link can open a study at one file. A
// claim's evidence opens its files there.

/** The statuses in the order a reader weighs them. */
const ORDER = ['proved', 'computed', 'derived', 'stated', 'refuted', 'retracted']

/** How many claims stand at each status: "35 claims: 7 proved, 9 computed, ...". */
function tally(claims: Claim[]) {
  const n = (w: string) => claims.filter((c) => statusWord(c.status) === w).length
  const parts = ORDER.filter((w) => n(w)).map((w) => `${n(w)} ${w}`)
  return `${claims.length} claims: ${parts.join(', ')}`
}

/** A claim's evidence: each file, by its name, opening in the files below. */
function Evidence({ claim, open }: { claim: Claim; open: (path: string) => void }) {
  if (!claim.evidence.length) return null
  return (
    <ul aria-label={`evidence for ${claim.id}`} className="mt-1 flex flex-wrap gap-x-3 gap-y-1 text-xs">
      {claim.evidence.map((path) => (
        <li key={path} className="min-w-0">
          <TextLink
            href={`?file=${encodeURIComponent(path)}`}
            title={path}
            className="font-mono break-all"
            onClick={(e) => {
              e.preventDefault()
              open(path)
            }}
          >
            {path.split('/').pop()}
          </TextLink>
        </li>
      ))}
    </ul>
  )
}

/** A claim's status as a badge: a result checked here (derived, computed, proved) in the accent, one refuted or
 *  retracted in danger, one only stated in gray. */
function StatusBadge({ claim }: { claim: Claim }) {
  const word = statusWord(claim.status)
  const tone = word === 'refuted' || word === 'retracted' ? 'danger' : word === 'stated' ? 'gray' : 'accent'
  return <Badge tone={tone}>{word}</Badge>
}

export function Study() {
  const { slug = '' } = useParams()
  const study = useStudy(slug)
  const [params, setParams] = useSearchParams()
  const picked = params.get('file')
  // A file opened from a claim: the tree remounts to show the folders it sits in, and the files come into view.
  const [reveal, setReveal] = useState<string | null>(null)
  useMeta(study.state === 'ready' ? study.value.title : 'Studies', study.state === 'ready' ? study.value.question : '')
  if (study.state === 'missing') return <NotFound />
  if (study.state === 'loading') return null
  const s = study.value
  const pick = (path: string) => setParams({ file: path }, { replace: true, preventScrollReset: true })
  const open = (path: string) => {
    pick(path)
    setReveal(path)
    requestAnimationFrame(() => document.getElementById('files')?.scrollIntoView({ block: 'start' }))
  }
  return (
    <div className="mx-auto max-w-6xl px-6 py-16">
      <div className="max-w-prose">
        <Heading level={1} className="mb-4">
          {s.title}
        </Heading>
        <Text quiet>{s.question}</Text>
        {/* Its DOI, or "doi pending" until it has one: a study can be shown here before it is deposited. */}
        <ul aria-label="where this study is published" className="mt-4 flex flex-wrap gap-x-6 gap-y-1 text-sm">
          {s.doi ? (
            <li>
              <TextLink href={`https://doi.org/${s.doi}`}>DOI {s.doi}</TextLink>
            </li>
          ) : (
            <li className="text-neutral-11">DOI pending</li>
          )}
          {s.repository && (
            <li>
              <TextLink href={s.repository}>GitHub</TextLink>
            </li>
          )}
        </ul>
      </div>

      <section aria-labelledby="papers" className="mt-14 max-w-prose">
        <Heading level={2} size={4} id="papers" className="mb-4">
          Papers
        </Heading>
        <ul className="flex flex-col gap-4">
          {s.papers.map((p) => (
            <li key={p.folder} className="flex flex-col gap-1">
              <TextLink href={fileUrl(s.slug, p.pdf)}>{p.title}</TextLink>
              <Text size="sm" quiet>
                {p.date}
                {/* A reading copy set as an 1870s Macmillan book, beside the paper of record, where there is one. */}
                {p.edition && (
                  <>
                    {' · '}
                    <TextLink href={fileUrl(s.slug, p.edition)}>Macmillan edition</TextLink>
                  </>
                )}
              </Text>
            </li>
          ))}
        </ul>
      </section>

      <section aria-labelledby="claims" className="mt-14">
        <Heading level={2} size={4} id="claims" className="mb-2">
          Claims
        </Heading>
        <Text size="sm" quiet className="mb-4 max-w-prose">
          Each result the papers rest on, with how far it has been checked: stated (not yet re-examined), derived,
          computed or proved. A claim's files open below; the full evidence for each is in claims.md.
        </Text>
        <Text size="sm" className="mb-4 font-medium">
          {tally(s.claims)}
        </Text>
        {/* On a phone, a list: the number and status on one line, the statement below; from a tablet's width up, a
            table. */}
        <ul
          aria-label="all claims"
          className="flex flex-col divide-y divide-neutral-6 border-y border-neutral-6 sm:hidden"
        >
          {s.claims.map((c) => (
            <li key={c.id} className="flex flex-col gap-1 py-3 text-sm">
              <span className="flex items-center gap-2">
                <span className="font-mono text-xs text-neutral-11">{c.id}</span>
                <StatusBadge claim={c} />
              </span>
              <span className="text-neutral-12">{c.statement}</span>
              <Evidence claim={c} open={open} />
            </li>
          ))}
        </ul>
        <div className="hidden sm:block">
          <Table aria-label="all claims">
            <TableHeader>
              <TableRow>
                <TableHead>Claim</TableHead>
                <TableHead>Statement</TableHead>
                <TableHead>Status</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {s.claims.map((c) => (
                <TableRow key={c.id}>
                  <TableCell className="align-top font-mono text-xs">{c.id}</TableCell>
                  <TableCell className="align-top">
                    {c.statement}
                    <Evidence claim={c} open={open} />
                  </TableCell>
                  <TableCell className="align-top whitespace-nowrap">
                    <StatusBadge claim={c} />
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </div>
      </section>

      <section aria-labelledby="files" className="mt-14">
        <Heading level={2} size={4} id="files" className="mb-2">
          Files
        </Heading>
        <Text size="sm" quiet className="mb-4 max-w-prose">
          The papers, the code that produces every number in them, the logs of every run, and the claims.
        </Text>
        <div className="flex flex-col overflow-hidden rounded-lg border border-neutral-6 sm:h-[80vh] sm:flex-row">
          <div className="max-h-72 shrink-0 overflow-auto border-b border-neutral-6 py-2 sm:max-h-none sm:w-72 sm:border-e sm:border-b-0">
            <FileTree key={reveal ?? ''} tree={s.tree} selected={picked} onSelect={pick} reveal={reveal} />
          </div>
          {/* On a phone the file takes most of the screen's height, its own (flex-none: flex-1's zero basis would
              override it); beside the tree, the rest of the row. */}
          <div className="flex h-[70vh] min-w-0 flex-none flex-col sm:h-auto sm:flex-1">
            <div className="flex h-9 shrink-0 items-center border-b border-neutral-6 px-3">
              <span className="min-w-0 truncate font-mono text-[11px] text-neutral-12" title={picked ?? undefined}>
                {picked ?? 'No file picked'}
              </span>
            </div>
            <FileView slug={s.slug} path={picked} />
          </div>
        </div>
      </section>
    </div>
  )
}
