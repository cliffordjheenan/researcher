import { useMemo, useState } from 'react'
import { File, FileCode, FileText, Folder } from 'lucide-react'
import { Tree, type TreeItem } from 'thriftyui/tree'
import type { FileNode } from '../../content/studies'

// A study's files as a tree, as Researcher shows them: the study's
// folder as the first row, open; folders before files, each in name order; a
// folder icon for a folder, an icon by kind for a file. Read only. The tree,
// its keys and its roles are the kit's Tree (the W3C's Tree View pattern).

function iconFor(name: string) {
  if (/\.(rs|lean|ts|tsx|js|py|toml|json|tex|bib)$/.test(name)) return FileCode
  if (/\.(md|txt|log|csv)$/.test(name)) return FileText
  return File
}

const toItem = (node: FileNode): TreeItem => {
  const Icon = node.children ? Folder : iconFor(node.name)
  return {
    id: node.path,
    label: node.name,
    icon: <Icon strokeWidth={1.75} />,
    children: node.children?.map(toItem),
  }
}

/** The folders a file sits in, from the study's folder down. */
const foldersOf = (path: string) =>
  path
    .split('/')
    .slice(0, -1)
    .map((_, i, all) => all.slice(0, i + 1).join('/'))

/** The tree opens at the study's folder, and at the folders of `reveal` (else `selected`) as it mounts: a file opened
 *  from a claim's evidence shows where it sits. */
export function FileTree({
  tree,
  selected,
  onSelect,
  reveal,
}: {
  tree: FileNode
  selected: string | null
  onSelect: (path: string) => void
  reveal?: string | null
}) {
  const items = useMemo(() => [toItem(tree)], [tree])
  const [open] = useState(() => {
    const shown = reveal ?? selected
    return [tree.path, ...(shown ? foldersOf(shown) : [])]
  })
  return <Tree items={items} selected={selected} onSelect={onSelect} defaultOpen={open} aria-label="files" />
}
