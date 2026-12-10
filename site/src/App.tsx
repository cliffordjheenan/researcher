import { useEffect } from 'react'
import { Link, Route, Routes } from 'react-router'
import { Layout, Page, PageContent, PageHeader } from 'thriftyui/page'
import { setDark } from 'thriftyui/set-dark'
import { useMediaQuery } from 'thriftyui/use-media-query'
import { NotFound } from './pages/NotFound'
import { Studies } from './pages/Studies'
import { Study } from './pages/Study'
import { SITE } from './site'

// The site: the kit's Page, its header and its content (thriftyui.com/components/page), the studies at /, each study
// at /<slug>. Light or dark as the system is (thriftyui.com/guides/dark-mode, "Follow the system"); index.html sets
// the class before the first paint.
export default function App() {
  const dark = useMediaQuery('(prefers-color-scheme: dark)')
  useEffect(() => {
    setDark(dark)
  }, [dark])
  return (
    <Layout>
      <Page>
        <PageHeader>
          <Link to="/" className="self-center px-6 text-sm font-semibold text-neutral-12">
            {SITE}
          </Link>
        </PageHeader>
        <PageContent id="main">
          <Routes>
            <Route path="/" element={<Studies />} />
            <Route path="/:slug" element={<Study />} />
            <Route path="*" element={<NotFound />} />
          </Routes>
        </PageContent>
      </Page>
    </Layout>
  )
}
