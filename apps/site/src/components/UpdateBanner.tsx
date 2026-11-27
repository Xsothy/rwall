import { Link } from '@tanstack/react-router'
import { shipped as releases } from '../content/releases'
import { isOlderThan, tellsAboutUpdates } from '../lib/releases'

/** The newest release: the first entry of releases.ts (scripts/version.mjs adds new ones on top). */
const newest = releases[0]?.version

/**
 * For people who already have an older RWall: install the newest over it.
 * The "from now on" line only shows once the newest version checks for updates itself (0.8.0+).
 * `here` = the version whose page this is, so the newest page doesn't link to itself.
 */
export function UpdateBanner({ here }: { here?: string }) {
  if (!newest) return null
  return (
    <aside className="callout-note update-banner" aria-label="Updating RWall">
      <p>
        <b>Already have RWall?</b> Install{' '}
        {here === newest ? (
          newest
        ) : (
          <Link to="/releases/$version" params={{ version: newest }}>
            {newest}
          </Link>
        )}{' '}
        over it. Your settings stay.
        {tellsAboutUpdates(newest) ? ' From now on RWall tells you about updates.' : null}
      </p>
    </aside>
  )
}

/** On an old release page: says so and links to the newest. Renders nothing on the newest page. */
export function OldVersionNotice({ version }: { version: string }) {
  if (!newest || !isOlderThan(version, newest)) return null
  return (
    <p className="old-version" role="note">
      This is an old version.{' '}
      <Link to="/releases/$version" params={{ version: newest }}>
        The newest is {newest} <span aria-hidden="true">→</span>
      </Link>
    </p>
  )
}
