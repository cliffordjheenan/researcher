import { useCallback, useEffect, useState } from 'react'
import { invoke, isTauri } from '@tauri-apps/api/core'

// Run, for the picked file of the open study: whether it is a test or a proof and what running it does
// (`run_info`), its last run from the study's runs/ (`last_run`), and running it (`run_file`): src-tauri/src/run.rs.
// A plugin file (Researcher tab) never runs.

export interface Runnable {
  cwd: string
  command: string
  blocked: string | null
}
export interface RunRecord {
  when: string
  command: string
  ok: boolean
  output: string
  seconds: number | null
}

const errorText = (e: unknown) => (e instanceof Error ? e.message : String(e))

export function useRun(path: string | null) {
  const [info, setInfo] = useState<{ path: string; runnable: Runnable | null } | null>(null)
  const [last, setLast] = useState<{ path: string; record: RunRecord | null } | null>(null)
  const [running, setRunning] = useState<string | null>(null)
  const [problem, setProblem] = useState<{ path: string; text: string } | null>(null)
  const studyFile = path && !path.startsWith('@researcher/') && isTauri() ? path : null
  useEffect(() => {
    if (!studyFile) return
    let live = true
    invoke<Runnable | null>('run_info', { path: studyFile }).then(
      (r) => live && setInfo({ path: studyFile, runnable: r }),
      () => live && setInfo({ path: studyFile, runnable: null }),
    )
    invoke<RunRecord | null>('last_run', { path: studyFile }).then(
      (r) => live && setLast({ path: studyFile, record: r }),
      () => {},
    )
    return () => {
      live = false
    }
  }, [studyFile])
  const run = useCallback(async () => {
    if (!studyFile) return
    setRunning(studyFile)
    setProblem(null)
    try {
      const record = await invoke<RunRecord>('run_file', { path: studyFile })
      setLast({ path: studyFile, record })
      return record
    } catch (e) {
      setProblem({ path: studyFile, text: errorText(e) })
      return null
    } finally {
      setRunning(null)
    }
  }, [studyFile])
  return {
    /** What Run does for this file; null when it is not a test or a proof. */
    runnable: info?.path === studyFile ? info.runnable : null,
    last: last?.path === studyFile ? last.record : null,
    running: running !== null && running === studyFile,
    problem: problem?.path === studyFile ? problem.text : null,
    run,
  }
}

export type RunState = ReturnType<typeof useRun>
