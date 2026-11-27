import { downloadUrl } from '../content/downloads'

/** The version that brought "Add to RWall" (the rwall:// link and the Get more page). */
export const ADD_SINCE = '0.9.0'

/**
 * "Add to RWall": an rwall:// link. The link only holds the kind and the id; RWall looks the
 * rest up in catalog.json and always asks before it downloads anything.
 * Shown only when the pack has a download, the same rule as DownloadButton.
 */
export function AddToRwall({ kind, id, file }: { kind: 'theme' | 'widget'; id: string; file: string }) {
  if (!downloadUrl(file)) return null
  return (
    <a
      className="btn primary"
      href={`rwall://add/${kind}/${id}`}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M12 5v14M5 12h14" />
      </svg>
      Add to RWall
    </a>
  )
}

/** The short line that goes with the button. */
export function AddToRwallNote() {
  return <p className="note add-note">Needs RWall {ADD_SINCE} or newer. Or download the zip.</p>
}
