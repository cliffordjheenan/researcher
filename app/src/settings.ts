import { useCallback, useEffect, useState } from 'react'
import { useMediaQuery } from 'thriftyui/use-media-query'
import { setDark } from 'thriftyui/set-dark'

// The app's settings, kept in this window's storage: the theme and
// finish, worn on the document's root as the kit's theme reads them
// (kit/src/theme.css): the .dark class, and data-finish; with the fish
// tank, its loop as the kit's patterns.css reads it,
// data-finish-motion="loop" -- "Fish tank, loop", its own choice in the
// Finish list, as in Thrifty Builder (ThriftyUI's builder/src/settings.ts).
// public/first-theme.js sets them before the first paint from the same
// storage.

export type ThemeChoice = 'light' | 'dark' | 'system'
export type FinishChoice = 'metal' | 'none' | 'zebra' | 'leopard' | 'tiger' | 'funfetti' | 'sky' | 'fishtank'
export interface Settings {
  theme: ThemeChoice
  finish: FinishChoice
  /** The fish tank's: swimming on hover, or all the time. */
  motion: 'hover' | 'loop'
}

export const THEMES: { value: ThemeChoice; label: string }[] = [
  { value: 'light', label: 'Light' },
  { value: 'dark', label: 'Dark' },
  { value: 'system', label: 'System' },
]

export const FINISHES: { value: FinishChoice; label: string }[] = [
  { value: 'metal', label: 'Metal' },
  { value: 'none', label: 'None' },
  { value: 'zebra', label: 'Zebra' },
  { value: 'leopard', label: 'Leopard' },
  { value: 'tiger', label: 'Tiger' },
  { value: 'funfetti', label: 'Funfetti' },
  { value: 'sky', label: 'Sky' },
  { value: 'fishtank', label: 'Fish tank' },
]

/** The finishes that move, each with a Loop of its own in the list. */
const MOVING: FinishChoice[] = ['fishtank']
const LOOP = '-loop'

/** The Finish list's choices: each finish, and after a moving one its loop ("Fish tank, loop"). */
export const WHEEL_FINISHES: { value: string; label: string }[] = FINISHES.flatMap((f) =>
  MOVING.includes(f.value) ? [f, { value: f.value + LOOP, label: `${f.label}, loop` }] : [f],
)

/** The settings' finish as the list's value. */
export const finishOnWheel = (s: Settings) => (MOVING.includes(s.finish) && s.motion === 'loop' ? s.finish + LOOP : s.finish)

/** A list value as the settings' finish and motion. */
export const finishFromWheel = (v: string): Pick<Settings, 'finish' | 'motion'> =>
  v.endsWith(LOOP) ? { finish: v.slice(0, -LOOP.length) as FinishChoice, motion: 'loop' } : { finish: v as FinishChoice, motion: 'hover' }

const KEY = 'terminal-and-files-settings'
const DEFAULTS: Settings = { theme: 'system', finish: 'metal', motion: 'hover' }

function load(): Settings {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? '{}')
    return {
      theme: THEMES.some((t) => t.value === saved.theme) ? saved.theme : DEFAULTS.theme,
      finish: FINISHES.some((f) => f.value === saved.finish) ? saved.finish : DEFAULTS.finish,
      motion: saved.motion === 'loop' ? 'loop' : 'hover',
    }
  } catch {
    return DEFAULTS
  }
}

export function useSettings() {
  const [settings, setSettings] = useState(load)
  const system = useMediaQuery('(prefers-color-scheme: dark)')
  const dark = settings.theme === 'system' ? system : settings.theme === 'dark'
  useEffect(() => {
    setDark(dark)
  }, [dark])
  useEffect(() => {
    const root = document.documentElement
    root.dataset.finish = settings.finish
    if (MOVING.includes(settings.finish) && settings.motion === 'loop') root.dataset.finishMotion = 'loop'
    else delete root.dataset.finishMotion
  }, [settings.finish, settings.motion])
  // The same function every render.
  const change = useCallback(
    (next: Partial<Settings>) =>
      setSettings((s) => {
        const merged = { ...s, ...next }
        try {
          localStorage.setItem(KEY, JSON.stringify(merged))
        } catch {
          // Not kept; the choice still holds until the window closes.
        }
        return merged
      }),
    [],
  )
  return [settings, change] as const
}
