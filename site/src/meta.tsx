import { useEffect } from 'react'
import { SITE } from './site'

/** The page's title and description, in the tab and for whatever reads the page once it has run. */
export function useMeta(title: string | null, description: string) {
  useEffect(() => {
    document.title = title ? `${title} - ${SITE}` : SITE
    document.querySelector('meta[name="description"]')?.setAttribute('content', description)
  }, [title, description])
}
