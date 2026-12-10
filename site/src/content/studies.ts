import { useEffect, useState } from 'react'

// The studies, as scripts/studies.mjs writes them into public/study-data/: a list
// (index.json), and for each study its own index.json and its public files
// under files/. The pages fetch them; nothing about a study is written here.

export interface FileNode {
  name: string
  /** From the study's folder, "/" between parts; "" for the folder itself. */
  path: string
  /** A folder's; none for a file. */
  children?: FileNode[]
}

export interface Paper {
  folder: string
  title: string
  date: string
  /** From the study's folder. */
  pdf: string
  /** Its Macmillan edition, from the study's folder, where it has one: a reading copy beside the paper of record. */
  edition?: string
}

export interface Claim {
  id: string
  statement: string
  /** As claims.md gives it: stated, derived, computed, proved, refuted or retracted, then its details. */
  status: string
  /** Whether the claim's plain statement has been accepted. */
  accepted: boolean
  /** The study's files its evidence names: its tests, proofs and their run logs. */
  evidence: string[]
}

export interface Study {
  slug: string
  title: string
  question: string
  /** Its DOI on Zenodo, from its CITATION.cff; '' before it has one. */
  doi?: string
  /** Its GitHub repository's address, once the repository is public; '' before. */
  repository?: string
  papers: Paper[]
  claims: Claim[]
  tree: FileNode
}

export interface StudySummary {
  slug: string
  title: string
  question: string
  papers: number
  claims: number
}

const BASE = `${import.meta.env.BASE_URL}study-data/`

/** A study's file, by its path from the study's folder. */
export const fileUrl = (slug: string, path: string) =>
  `${BASE}${slug}/files/${path.split('/').map(encodeURIComponent).join('/')}`

type Loaded<T> = { state: 'loading' } | { state: 'ready'; value: T } | { state: 'missing' }

function useJson<T>(url: string): Loaded<T> {
  const [loaded, setLoaded] = useState<{ url: string; result: Loaded<T> } | null>(null)
  useEffect(() => {
    let live = true
    fetch(url)
      .then((r) => (r.ok ? r.json() : Promise.reject(new Error(String(r.status)))))
      .then(
        (value: T) => live && setLoaded({ url, result: { state: 'ready', value } }),
        () => live && setLoaded({ url, result: { state: 'missing' } }),
      )
    return () => {
      live = false
    }
  }, [url])
  return loaded?.url === url ? loaded.result : { state: 'loading' }
}

export const useStudies = () => useJson<StudySummary[]>(`${BASE}index.json`)

export const useStudy = (slug: string) => useJson<Study>(`${BASE}${encodeURIComponent(slug)}/index.json`)

/** A claim's status, its first word: stated, derived, computed, proved, refuted or retracted. */
export const statusWord = (status: string) => status.match(/^[a-z]+/)?.[0] ?? 'stated'
