import { Link } from 'react-router'
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from 'thriftyui/empty'
import { Heading, Link as TextLink, Text } from 'thriftyui/typography'
import { useStudies } from '../content/studies'
import { useMeta } from '../meta'
import { ABOUT } from '../site'

// The studies: each one's title, its question and what it holds, linking to its page (Study.tsx). Read from
// public/study-data/index.json, which scripts/studies.mjs writes from studies.json.
export function Studies() {
  useMeta(null, ABOUT)
  const studies = useStudies()
  return (
    <div className="mx-auto max-w-prose px-6 py-16">
      <Heading level={1} className="mb-4">
        Studies
      </Heading>
      <Text quiet className="mb-12">
        {ABOUT}
      </Text>
      {studies.state === 'ready' && studies.value.length ? (
        <ul aria-label="studies" className="flex flex-col gap-10">
          {studies.value.map((s) => (
            <li key={s.slug} className="flex flex-col gap-2">
              <Heading level={2} size={4}>
                <TextLink asChild>
                  <Link to={`/${s.slug}`}>{s.title}</Link>
                </TextLink>
              </Heading>
              <Text quiet>{s.question}</Text>
              <Text size="sm" quiet>
                {count(s.papers, 'paper')}, {count(s.claims, 'claim')}
              </Text>
            </li>
          ))}
        </ul>
      ) : studies.state === 'loading' ? null : (
        <Empty>
          <EmptyHeader>
            <EmptyTitle asChild>
              <h2>No studies yet</h2>
            </EmptyTitle>
            <EmptyDescription>
              Add a study to studies.json (studies.example.json shows how), then restart the site. The README says
              more.
            </EmptyDescription>
          </EmptyHeader>
        </Empty>
      )}
    </div>
  )
}

function count(n: number, word: string): string {
  return `${n} ${word}${n === 1 ? '' : 's'}`
}
