import { useEffect, useMemo, useRef, useState } from 'react'
import { cn } from 'thriftyui/cn'
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from 'thriftyui/empty'
import { Markdown } from 'thriftyui/markdown'
import { Spinner } from 'thriftyui/spinner'
import { fileUrl } from '../../content/studies'
import { highlight, langOf, prepare, type Token } from './highlight'

// The picked file of a study, read only, as Researcher shows it:
//   Markdown   formatted (the kit's Markdown, with GitHub's tables)
//   PDF        the paper's pages, in the browser's own PDF view
//   picture    at its own size or smaller, never enlarged
//   text       the lines, numbered, coloured by language (highlight.ts),
//              dark always; shown once coloured, or plain if that takes
//              over WAIT ms. A log opens at its end, where its newest run is.
// Each body is a tab stop, so the keyboard can scroll it.

const NOTE = 'm-auto px-6 text-center text-xs tracking-wide text-neutral-11'
const SCROLL =
  'min-h-0 flex-1 overflow-auto focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-focus'

/** How long a file may wait for its colours before it shows plain, in ms. */
const WAIT = 200

const PICTURE = /\.(png|jpe?g|gif|webp|svg)$/i

export function FileView({ slug, path }: { slug: string; path: string | null }) {
  useEffect(prepare, [])
  if (!path)
    return (
      <Empty className="m-auto">
        <EmptyHeader>
          <EmptyTitle>No file picked</EmptyTitle>
          <EmptyDescription>Pick a file from the list to read it here.</EmptyDescription>
        </EmptyHeader>
      </Empty>
    )
  const url = fileUrl(slug, path)
  const name = path.split('/').pop() ?? path
  if (/\.pdf$/i.test(path))
    return <iframe key={url} src={url} title={name} className="min-h-0 w-full flex-1 border-0 bg-neutral-1" />
  if (PICTURE.test(path))
    return (
      <div className="flex min-h-0 flex-1 items-center justify-center overflow-auto p-4">
        <img src={url} alt={name} className="max-h-full max-w-full object-contain" />
      </div>
    )
  return <TextFile key={url} url={url} path={path} />
}

function TextFile({ url, path }: { url: string; path: string }) {
  const [text, setText] = useState<string | null>(null)
  const [failed, setFailed] = useState(false)
  useEffect(() => {
    let live = true
    fetch(url)
      .then((r) => (r.ok ? r.text() : Promise.reject(new Error(String(r.status)))))
      .then(
        (t) => live && setText(t),
        () => live && setFailed(true),
      )
    return () => {
      live = false
    }
  }, [url])
  if (failed) return <div className={NOTE}>This file could not be loaded. Reload the page to try again.</div>
  if (text === null)
    return (
      <div className={NOTE}>
        <Spinner label="Loading the file" />
      </div>
    )
  if (/\.md$/i.test(path))
    return (
      <div tabIndex={0} aria-label={path} className={SCROLL}>
        <Markdown className="mx-auto max-w-3xl px-6 py-6">{text}</Markdown>
      </div>
    )
  return <Code path={path} text={text} />
}

function Code({ path, text }: { path: string; text: string }) {
  const lines = useMemo(() => text.replace(/\n$/, '').split('\n'), [text])
  const [coloured, setColoured] = useState<{ text: string; lines: Token[][] } | null>(null)
  useEffect(() => {
    if (!langOf(path)) return
    let live = true
    highlight(text, path).then(
      (t) => live && t && setColoured({ text, lines: t }),
      () => {},
    )
    return () => {
      live = false
    }
  }, [path, text])
  // Plain only if colouring is slow, so a file does not flash from plain to coloured as it opens.
  const [waited, setWaited] = useState<string | null>(null)
  useEffect(() => {
    const t = setTimeout(() => setWaited(text), WAIT)
    return () => clearTimeout(t)
  }, [text])
  const box = useRef<HTMLDivElement>(null)
  useEffect(() => {
    if (/\.log$/i.test(path) && box.current) box.current.scrollTop = box.current.scrollHeight
  }, [path, text])
  const tokens = coloured?.text === text ? coloured.lines : null
  const shown = tokens || !langOf(path) || waited === text
  return (
    <div ref={box} tabIndex={0} aria-label={path} className={cn('dark bg-neutral-1 text-neutral-12', SCROLL)}>
      <pre className={cn('min-w-max py-2 font-mono text-[12px] leading-5', !shown && 'invisible')}>
        {lines.map((line, i) => (
          <div key={i} className="flex">
            <span aria-hidden className="w-12 shrink-0 pr-3 text-right text-neutral-11 select-none">
              {i + 1}
            </span>
            <code className="pr-4 whitespace-pre">
              {tokens?.[i]
                ? tokens[i].map((t, k) => (
                    <span key={k} style={{ color: t.color, fontStyle: t.fontStyle === 1 ? 'italic' : undefined }}>
                      {t.content}
                    </span>
                  ))
                : line}
            </code>
          </div>
        ))}
      </pre>
    </div>
  )
}
