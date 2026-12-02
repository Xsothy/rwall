import { createFileRoute, Link } from '@tanstack/react-router'
import { CodeBlock } from '../components/CodeBlock'
import { AddToRwall, AddToRwallNote } from '../components/AddToRwall'
import { DownloadButton } from '../components/DownloadButton'
import { Heading } from '../components/Heading'
import { Inline } from '../components/Inline'
import type { Widget, WidgetSetting } from '../content/types'
import {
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

function WidgetCard({ w, first }: { w: Widget; first: boolean }) {
  return (
    <article className="card widget-card" aria-labelledby={`w-${w.id}`}>
      <header className="widget-head">
        <div>
          <Heading level={3} id={`w-${w.id}`} label={w.name}>
            {w.name}
          </Heading>
          <p className="meta">
            Version {w.version} · by {w.author}
            {first ? <span className="chip">the first widget</span> : null}
            {w.bundled ? <span className="chip">comes with RWall</span> : null}
            {w.draggable ? <span className="chip">draggable</span> : null}
          </p>
        </div>
        <div className="widget-get">
          <div className="try-add">
            <AddToRwall kind="widget" id={w.id} file={w.file} />
            <DownloadButton file={w.file} sizeBytes={w.sizeBytes} label="Download widget pack" />
          </div>
          <AddToRwallNote />
        </div>
      </header>
      <p>{w.description}</p>
      {w.bundled ? (
        <p>
          The RWall installer puts it in RWall's widgets folder, with its source as an example, so there is nothing to
          download: switch on <b>Show it</b> on its card in <b>rwall Settings</b> → <b>Widgets</b>. The pack is for
          sharing it, or for putting it back after removing it.
        </p>
      ) : null}
      {w.settings.length ? (
        <>
          <p className="widget-sub">Its settings (on its card in Settings → Widgets)</p>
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
        </>
      ) : null}
      <p className="note">
        The pack holds the widget's folder (<code>{w.id}/</code>) with <code>widget.toml</code>, <code>widget.wasm</code>{' '}
        and its source.
      </p>
    </article>
  )
}

function Widgets() {
  return (
    <div className="wrap page narrow-ish">
      <header className="page-head">
        <h1>Widgets</h1>
        <p className="lede">{widgetIntro}</p>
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
          .
        </p>
        <p>
          Since <Link to="/releases/$version" params={{ version: '0.9.4' }}>RWall 0.9.4</Link> nothing is
          pre-installed: add the <b>Clock</b> and the <b>Piano</b> (with its recorded notes) in <b>rwall Settings</b> →{' '}
          <b>Get more</b> → <b>Widgets</b>, only if you want them.
        </p>
      </header>

      <section aria-labelledby="import">
        <Heading level={2} id="import" label="Add widgets">
          Add widgets
        </Heading>
        <ol className="plain-steps">
          {importSteps.map((s, i) => (
            <li key={i}>
              <Inline text={s} />
            </li>
          ))}
        </ol>
        <CodeBlock code={enableToml} />
      </section>

      <section aria-labelledby="list">
        <Heading level={2} id="list" label="Widgets">
          Widgets
        </Heading>
        {widgets.length ? (
          <div className="widget-list">
            {widgets.map((w, i) => (
              <WidgetCard key={w.id} w={w} first={i === 0} />
            ))}
          </div>
        ) : (
          <p className="empty">Widgets are on their way.</p>
        )}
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
