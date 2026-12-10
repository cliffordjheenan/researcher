import { useFile } from './use-file'
import { useRun } from './use-run'

/** What the file view's header and body share (FileView.tsx): the file
 *  picked, what it holds, and its Run. A plugin file's path starts with
 *  `@researcher/`. */
export function useFileView(path: string | null) {
  const content = useFile(path)
  const run = useRun(path)
  return { path, content, run }
}

export type FileViewState = ReturnType<typeof useFileView>
