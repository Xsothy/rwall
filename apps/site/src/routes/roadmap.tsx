import { createFileRoute, Link } from '@tanstack/react-router'
import type { ReactNode } from 'react'
import { Heading } from '../components/Heading'
import { seo } from '../lib/seo'

export const Route = createFileRoute('/roadmap')({
  head: () =>
    seo(
      'Roadmap',
      'What is coming next to RWall: snow that settles on the ground and trees, ponds that freeze with the real temperature, one picture instead of four, and more. The theme list with "Add to RWall" arrived in 0.9.0.',
    ),
  component: Roadmap,
})

type Step = { title: string; status: string; points: string[] }

const next: Step = {
  title: 'Snow that settles',
  status: 'Next',
  points: [
    'Today RWall has falling snow. Next, the snow stays: it builds up on the ground, on tree tops, bushes, rocks and roofs, over a few minutes.',
    'It comes in a few clear steps (a few patches, then more, then everything white), never as a slow fade, so it stays crisp pixel art.',
    'Only the lit tops of trees and roofs get snow, and the dark outlines stay, so the scene still reads clearly.',
    'Colours turn a little colder and the shadows turn blue as winter sets in.',
    'Ponds freeze from the shore inwards, with glare lines and a few cracks, then snow lands on the ice.',
  ],
}

const weather = [
  'It only happens in snowy scenes, never in rain, sun or fog.',
  'How hard it really snows outside sets how much settles: light snow leaves a few patches, heavy snow covers everything.',
  'How cold it really is sets the pond: above 0 °C it stays water, just below 0 °C ice forms at the edge, and at about −5 °C or colder the whole pond freezes.',
  'When the snow stops, it stays a while, then melts away in the same steps.',
  'Picking the snow look by hand shows the full effect.',
]

const onePicture: Step = {
  title: 'One picture is enough',
  status: 'Planned',
  points: [
    'Today a scene needs four pictures: dawn, day, dusk and night, all with the same framing.',
    'Next, you only add the Day picture. RWall makes dawn, dusk and night from it by itself, with a colour lookup table: each colour of the picture is swapped for its evening or night colour.',
    'Pixel art stays crisp, because colours are swapped one for one, not blurred or painted over.',
    'Your own four pictures still work, and win when you have them.',
  ],
}

const later: Step[] = [
  {
    title: 'A theme list inside RWall',
    status: 'Done in 0.9.0',
    points: [
      'RWall Settings has a "Get more" page with the themes and widgets from this site. It only looks at the list when you open that page.',
      'Every theme and widget on this site has an "Add to RWall" button. RWall always asks you first, and only downloads from this site\'s own storage.',
      'RWall checks the size and the checksum of the download, and checks the pack itself, before it adds anything.',
    ],
  },
  {
    title: 'Later',
    status: 'Ideas',
    points: [
      'Real speed numbers for each theme, measured on one reference PC.',
      'Sharing your own themes, checked by hand before anyone else can see them.',
      'A theme maker in the browser, with the live preview.',
    ],
  },
]

function StepCard({ s, id, children }: { s: Step; id: string; children?: ReactNode }) {
  return (
    <article className="card" aria-labelledby={id}>
      <Heading level={2} id={id} label={s.title}>
        {s.title} <span className="chip">{s.status}</span>
      </Heading>
      <ul className="plain-steps">
        {s.points.map((p, i) => (
          <li key={i}>{p}</li>
        ))}
      </ul>
      {children}
    </article>
  )
}

function Roadmap() {
  return (
    <div className="wrap page narrow-ish">
      <header className="page-head">
        <h1>Roadmap</h1>
        <p className="lede">What is coming next to RWall. Plans can change.</p>
        <p>
          The newest version is always on the <Link to="/releases">Releases</Link> page. Since 0.8.0, RWall tells you
          when an update is ready.
        </p>
      </header>

      <StepCard s={next} id="snow">
        <p className="widget-sub">Follows the real weather</p>
        <ul className="plain-steps">
          {weather.map((p, i) => (
            <li key={i}>{p}</li>
          ))}
        </ul>
        <p>
          On each theme's <Link to="/themes">live preview</Link> a "Snow" button will play the whole snowfall in about 15
          seconds.
        </p>
        <p className="note">
          Idea from SpriteCook's article{' '}
          <a href="https://www.spritecook.ai/blog/2d-pixel-art-snow-and-ice" rel="noopener noreferrer">
            2D pixel art snow and ice
          </a>
          .
        </p>
      </StepCard>

      <StepCard s={onePicture} id="one-picture">
        <p className="note">
          Idea from SpriteCook's article{' '}
          <a href="https://www.spritecook.ai/blog/pixel-art-day-night-cycle-color-lookup-table" rel="noopener noreferrer">
            Pixel art day and night cycle with a color lookup table
          </a>
          .
        </p>
      </StepCard>

      {later.map((s, i) => (
        <StepCard key={s.title} s={s} id={`later-${i}`} />
      ))}
    </div>
  )
}
