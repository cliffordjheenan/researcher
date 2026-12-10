import { Link } from 'react-router'
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle } from 'thriftyui/empty'
import { Link as TextLink } from 'thriftyui/typography'
import { useMeta } from '../meta'

export function NotFound() {
  useMeta('Not found', 'There is no page at this address.')
  return (
    <div className="mx-auto max-w-prose px-6 py-16">
      <Empty>
        <EmptyHeader>
          <EmptyTitle asChild>
            <h1>Not found</h1>
          </EmptyTitle>
          <EmptyDescription>There is no page at this address. It may have moved, or been mistyped.</EmptyDescription>
        </EmptyHeader>
        <EmptyContent>
          <TextLink asChild>
            <Link to="/">Back to the studies</Link>
          </TextLink>
        </EmptyContent>
      </Empty>
    </div>
  )
}
