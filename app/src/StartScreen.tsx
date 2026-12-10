import { useEffect, useState } from 'react'
import { invoke, isTauri } from '@tauri-apps/api/core'
import { open as openDialog } from '@tauri-apps/plugin-dialog'
import { FolderOpen, FolderPlus, X } from 'lucide-react'
import { Button } from 'thriftyui/button'
import { CELL, CELL_ICON, ROW } from 'thriftyui/cell'
import { cn } from 'thriftyui/cn'
import { Dialog, DialogClose, DialogContent, DialogFooter, DialogHeader, DialogTitle } from 'thriftyui/dialog'
import { Input } from 'thriftyui/input'
import { Label } from 'thriftyui/label'
import { Switch } from 'thriftyui/switch'
import { Textarea } from 'thriftyui/textarea'
import { Heading } from 'thriftyui/typography'

// The window before a study is open: Thrifty Builder's start screen, as
// ThriftyUI's Terminal and files template has it: the name, a line, New
// study and Open, and the recent studies in a list that scrolls past about
// six of them, each with an X that takes it off Recent. The whole window, no columns and no bar, since Settings and Claude
// belong to an open study.
//
// New study opens the kit's Dialog: its name, what it is about (kept word
// for word as its first sketch), whether it will need numbers or proofs
// (Rust and Lean, in compute/), and where it goes (Change... opens the
// Mac's folder picker). What it makes: src-tauri/src/folder.rs,
// create_study. Change... is the kit's button with an edge and the page's
// ground, as Builder's is.
//
// The page's main content, its name the page's one heading (axe-core,
// landmark-one-main and page-has-heading-one).

const OUTLINE = 'border border-neutral-6 bg-neutral-1 font-semibold text-neutral-12'

const nameOf = (path: string) => path.split('/').filter(Boolean).pop() ?? path

/** What New study sends to make one. */
export interface NewStudy {
  parent: string
  name: string
  question: string
  compute: boolean
}

export function StartScreen({
  recent,
  opening,
  error,
  onOpen,
  onCreate,
  onForget,
  askNew = 0,
}: {
  recent: string[]
  opening: boolean
  error: string | null
  onOpen: (path: string) => void
  /** Makes and opens a study; true when it was made. */
  onCreate: (study: NewStudy) => Promise<boolean>
  /** Takes a study off Recent; its folder and files stay where they are. */
  onForget?: (path: string) => void
  /** Counted up by the menu bar's New Study, which opens the New study dialog. */
  askNew?: number
}) {
  const [making, setMaking] = useState(false)
  const [asked, setAsked] = useState(askNew)
  if (askNew !== asked) {
    setAsked(askNew)
    setMaking(true)
  }
  const [name, setName] = useState('')
  const [question, setQuestion] = useState('')
  const [compute, setCompute] = useState(true)
  const [parent, setParent] = useState('')
  useEffect(() => {
    if (making && !parent && isTauri()) invoke<string>('default_parent').then(setParent, () => {})
  }, [making, parent])
  const openExisting = async () => {
    if (!isTauri()) return
    // Open starts where new ones are made (default_parent), as New's folder does.
    const where = await invoke<string>('default_parent').catch(() => '')
    const p = await openDialog({ directory: true, multiple: false, defaultPath: where || undefined }).catch(() => null)
    if (typeof p === 'string') onOpen(p)
  }
  const pickParent = async () => {
    if (!isTauri()) return
    const p = await openDialog({ directory: true, multiple: false, defaultPath: parent || undefined }).catch(() => null)
    if (typeof p === 'string') setParent(p)
  }
  return (
    <main className="flex h-dvh w-full flex-col items-center justify-center gap-4 overflow-y-auto bg-neutral-1 p-6 text-neutral-12">
      <Heading level={1} size={3} className="font-bold">
        Researcher
      </Heading>
      <p className="max-w-xs text-center text-xs text-neutral-11">Start a new study, or open one you have.</p>
      <div className="flex flex-wrap items-center justify-center gap-2">
        <Dialog open={making} onOpenChange={setMaking}>
          <Button variant="solid" onClick={() => setMaking(true)} disabled={opening}>
            <FolderPlus aria-hidden />
            New study
          </Button>
          <DialogContent>
            <form
              aria-label="New study"
              className="flex min-h-0 flex-1 flex-col"
              onSubmit={(e) => {
                e.preventDefault()
                if (name.trim() && parent) void onCreate({ parent, name: name.trim(), question, compute }).then((made) => made && setMaking(false))
              }}
            >
              <DialogHeader>
                <DialogTitle>
                  <span className="pattern-text">New study</span>
                </DialogTitle>
                <DialogClose aria-label="Close" className={CELL}>
                  <X aria-hidden className={CELL_ICON} />
                </DialogClose>
              </DialogHeader>
              <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-4">
                <div className="flex flex-col gap-1">
                  <Label htmlFor="new-study-name" className="text-xs">
                    Name
                  </Label>
                  <Input id="new-study-name" value={name} onChange={(e) => setName(e.target.value)} placeholder="my-study" autoFocus />
                </div>
                <div className="flex flex-col gap-1">
                  <Label htmlFor="new-study-question" className="text-xs">
                    What it's about
                  </Label>
                  <Textarea id="new-study-question" value={question} onChange={(e) => setQuestion(e.target.value)} aria-describedby="new-study-question-note" />
                  <p id="new-study-question-note" className="text-[11px] text-neutral-11">
                    In your own words. Kept as you wrote it, as the study's first sketch.
                  </p>
                </div>
                <div className="flex items-center justify-between gap-3">
                  <Label htmlFor="new-study-compute" className="text-xs">
                    Needs numbers or proofs
                  </Label>
                  <Switch id="new-study-compute" checked={compute} onCheckedChange={setCompute} />
                </div>
                <div className="flex flex-col gap-1">
                  <span className="text-xs font-medium">Where</span>
                  <div className="flex items-center gap-2">
                    <span className="min-w-0 flex-1 truncate font-mono text-[11px] text-neutral-11" title={parent}>
                      {parent || '…'}
                    </span>
                    <Button type="button" onClick={() => void pickParent()} className={OUTLINE}>
                      Change…
                    </Button>
                  </div>
                </div>
                {error && making && (
                  <p role="alert" className="text-[11px] text-danger-11">
                    {error}
                  </p>
                )}
              </div>
              <DialogFooter className="items-center justify-end gap-2 px-3">
                <DialogClose asChild>
                  <Button type="button" variant="ghost">
                    Cancel
                  </Button>
                </DialogClose>
                <Button type="submit" variant="solid" disabled={opening || !name.trim() || !parent}>
                  Create
                </Button>
              </DialogFooter>
            </form>
          </DialogContent>
        </Dialog>
        <Button onClick={() => void openExisting()} disabled={opening} className={OUTLINE}>
          <FolderOpen aria-hidden />
          Open
        </Button>
      </div>
      {error && !making && (
        <p role="alert" className="max-w-xs text-center text-[11px] text-danger-11">
          {error}
        </p>
      )}
      {recent.length > 0 && (
        <section aria-labelledby="recent-studies" className="flex w-full max-w-sm flex-col gap-1 pt-2">
          <p id="recent-studies" className="text-[10px] font-semibold tracking-wide text-neutral-11 uppercase">
            Recent
          </p>
          {/* The kit's rows (thriftyui/cell, ROW), in a list as tall as they
              are; past about six it scrolls with the system's own scroll bar.
              Each opens its study; its X takes it off Recent, the folder
              untouched. As Thrifty Builder's start screen has it. */}
          <ul className="flex max-h-[22rem] flex-col divide-y divide-neutral-6 overflow-y-auto">
            {recent.map((p) => (
              <li key={p} className="flex">
                <button type="button" disabled={opening} onClick={() => onOpen(p)} className={cn(ROW, 'min-w-0 flex-1 py-1.5')}>
                  <span className="min-w-0 flex-1">
                    <span className="block truncate text-neutral-12">{nameOf(p)}</span>
                    <span className="block truncate text-xs">{p}</span>
                  </span>
                </button>
                {onForget && (
                  <button
                    type="button"
                    disabled={opening}
                    onClick={() => onForget(p)}
                    aria-label={`Remove ${nameOf(p)} from Recent`}
                    title="Remove from Recent"
                    className={cn(CELL, 'me-1.5 size-8 shrink-0 self-center')}
                  >
                    <X aria-hidden className={CELL_ICON} />
                  </button>
                )}
              </li>
            ))}
          </ul>
        </section>
      )}
    </main>
  )
}
