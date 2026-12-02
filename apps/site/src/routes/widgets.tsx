import { createFileRoute, Link } from '@tanstack/react-router'
import { CodeBlock } from '../components/CodeBlock'
import { AddToRwall, AddToRwallNote } from '../components/AddToRwall'
import { DownloadButton } from '../components/DownloadButton'
import { Heading } from '../components/Heading'
import { Inline } from '../components/Inline'
import type { Addon, Widget, WidgetSetting } from '../content/types'
import {
  addons,
  buildCommands,
  enableToml,
  folderLayout,
  folderNotes,
  fullGuideNote,
  importSteps,
  makeYourOwn,
  shareNote,
  tomlExample,
  widgetIntro,
  widgetWhat,
  widgets,
  widgetsSince,
} from '../content/widgets'
import { seo } from '../lib/seo'

export const Route = createFileRoute('/widgets')({
  head: () =>
    seo('Widgets', 'RWall widgets: sandboxed add-ons that sit on top of your live wallpaper, as many as you like. Add them in Settings, the widget list (starting with the Clock), and how to make your own.'),
  component: Widgets,
})

const TYPE_LABEL: Record<WidgetSetting['type'], string> = {
  text: 'text',
  switch: 'on / off',
  select: 'choice',
  zones: 'time zones',
}

function showDefault(s: WidgetSetting) {
  if (s.default === undefined) return '—'
  if (typeof s.default === 'boolean') return s.default ? 'on' : 'off'
  return s.default === '' ? '(empty)' : s.default
}

function SettingsTable({ w }: { w: Widget }) {
  return (
    <details className="tile-more">
      <summary>Its settings ({w.settings.length})</summary>
      <div className="table-wrap">
        <table className="settings-table">
          <thead>
            <tr>
              <th scope="col">Setting</th>
              <th scope="col">Type</th>
              <th scope="col">Default</th>
            </tr>
          </thead>
          <tbody>
            {w.settings.map((s) => (
              <tr key={s.key}>
                <th scope="row">
                  <b>{s.label}</b> <code>{s.key}</code>
                  {s.help ? <small>{s.help}</small> : null}
                </th>
                <td data-label="Type">{TYPE_LABEL[s.type]}</td>
                <td data-label="Default">{typeof s.default === 'string' && s.default ? <code>{s.default}</code> : showDefault(s)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <p className="note">
        On its card in Settings → Widgets → Your widgets. The pack holds the widget's folder (<code>{w.id}/</code>)
        with <code>widget.toml</code>, <code>widget.wasm</code> and its source.
      </p>
    </details>
  )
}

function Thumb({ src, name }: { src: string; name: string }) {
  return (
    <div className="theme-thumb widget-thumb">
      <img src={src} alt={`${name} in RWall`} loading="lazy" decoding="async" />
    </div>
  )
}

/** A widget, as a card like the themes' (picture, name, what it does, add / download). */
function WidgetTile({ w }: { w: Widget }) {
  return (
    <article className="card theme-card" aria-labelledby={`w-${w.id}`}>
      <Thumb src={w.thumb ?? "/media/features/settings-widgets.webp"} name={w.name} />
      <div className="theme-body">
        <h3 id={`w-${w.id}`}>{w.name}</h3>
        <p className="meta">
          v{w.version} · by {w.author} · widget{w.draggable ? ' · draggable' : ''}
        </p>
        <p>{w.description}</p>
        <div className="theme-actions">
          <AddToRwall kind="widget" id={w.id} file={w.file} />
          <DownloadButton file={w.file} sizeBytes={w.sizeBytes} label="Download pack" />
        </div>
        <AddToRwallNote />
        {w.settings.length ? <SettingsTable w={w} /> : null}
      </div>
    </article>
  )
}

// The piano: an add-on (catalog `addons`), not a wasm widget. RWall 0.9.4 adds it from Get more;
// rwall:// links only know themes and widgets, so there is no "Add to RWall" button.
function AddonTile({ a }: { a: Addon }) {
  return (
    <article className="card theme-card" aria-labelledby={`a-${a.id}`}>
      <Thumb src={a.thumb} name={a.name} />
      <div className="theme-body">
        <h3 id={`a-${a.id}`}>{a.name}</h3>
        <p className="meta">
          v{a.version} · by {a.author} · add-on · needs RWall {a.minVersion}
        </p>
        <p>{a.description}</p>
        <p>
          Add it in <b>rwall Settings</b> → <b>Get more</b> → <b>Widgets</b> → <b>Add</b>. Then click the{' '}
          <b>♪ Piano</b> tab at the bottom of the desktop (or press <b>Ctrl+Alt+P</b>).
        </p>
        <div className="theme-actions">
          <DownloadButton file={a.file} sizeBytes={a.sizeBytes} label="Download the notes" />
        </div>
        <details className="tile-more">
          <summary>Had RWall before 0.9.4?</summary>
          <p className="note">
            You already have the piano: updating keeps it. The download is only for adding the notes by hand: unzip it
            into a <code>piano-samples</code> folder next to <code>rwall.exe</code>, then switch on{' '}
            <b>Show the piano tab</b> in Settings → Widgets → Piano.
          </p>
        </details>
      </div>
    </article>
  )
}

function Widgets() {
  const count = widgets.length + addons.length
  return (
    <div className="wrap page">
      <header className="page-head">
        <p className="eyebrow">Widgets</p>
        <h1>Small extras on your desktop.</h1>
        <p className="lede">{widgetIntro}</p>
        <p>
          Nothing is pre-installed since{' '}
          <Link to="/releases/$version" params={{ version: '0.9.4' }}>
            RWall 0.9.4
          </Link>
          : add only the ones you want. <a href="#import">How to add a widget</a> · <a href="#make">Make your own</a>
        </p>
      </header>

      {count ? (
        <div className="grid themes">
          {addons.map((a) => (
            <div key={a.id} id={`a-${a.id}-card`}>
              <AddonTile a={a} />
            </div>
          ))}
          {widgets.map((w) => (
            <div key={w.id} id={`w-${w.id}-card`}>
              <WidgetTile w={w} />
            </div>
          ))}
        </div>
      ) : (
        <p className="empty">Widgets are on their way.</p>
      )}

      <section aria-labelledby="what">
        <Heading level={2} id="what" label="What a widget is">
          What a widget is
        </Heading>
        {widgetWhat.map((p, i) => (
          <p key={i}>
            <Inline text={p} />
          </p>
        ))}
        <p>
          The widget system arrived in{' '}
          <Link to="/releases/$version" params={{ version: widgetsSince }}>
            RWall {widgetsSince}
          </Link>
          . The piano is not a sandboxed widget but part of RWall itself: what you add is its recorded notes.
        </p>
      </section>

      <section aria-labelledby="import">
        <Heading level={2} id="import" label="Add widgets">
          Add widgets
        </Heading>
        <p>
          The easy way: <b>rwall Settings</b> → <b>Get more</b> → <b>Widgets</b>, or <b>Add to RWall</b> on a card
          above. From a .zip or a folder:
        </p>
        <ol className="plain-steps">
          {importSteps.map((s, i) => (
            <li key={i}>
              <Inline text={s} />
            </li>
          ))}
        </ol>
        <CodeBlock code={enableToml} />
      </section>

      <section aria-labelledby="make">
        <Heading level={2} id="make" label="Make your own">
          Make your own
        </Heading>
        <p>A widget is a folder; the folder name is its id.</p>
        <CodeBlock code={folderLayout} />
        <ul className="plain-steps">
          {folderNotes.map((n, i) => (
            <li key={i}>
              <Inline text={n} />
            </li>
          ))}
        </ul>
        <p>
          <code>widget.toml</code> says what it is, and lists the settings that show up on its card in Settings →
          Widgets.
        </p>
        <CodeBlock code={tomlExample} />
        {makeYourOwn.map((p, i) => (
          <p key={i}>
            <Inline text={p} />
          </p>
        ))}
        <CodeBlock code={buildCommands} />
        <p>
          <Inline text={shareNote} />
        </p>
        <p className="callout-note">
          <Inline text={fullGuideNote} />
        </p>
      </section>
    </div>
  )
}
