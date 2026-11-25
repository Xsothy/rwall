import { createFileRoute } from '@tanstack/react-router'
import TimelineDemo from '../components/TimelineDemo'

// Dev preview of the Aceternity Timeline (npm run dev, then /dev/timeline). Nothing links here,
// so the prerender never writes it into dist/ and it is not deployed.
export const Route = createFileRoute('/dev/timeline')({
  head: () => ({ meta: [{ title: 'Timeline demo · RWall' }, { name: 'robots', content: 'noindex' }] }),
  component: TimelineDevPage,
})

function TimelineDevPage() {
  // tw-preflight: Tailwind's base reset, scoped to this block (see styles.css)
  return (
    <div className="tw-preflight">
      <TimelineDemo />
    </div>
  )
}
