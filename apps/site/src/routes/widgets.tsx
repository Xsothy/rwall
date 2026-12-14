import { createFileRoute, Link } from '@tanstack/react-router'
import { AddToRwall, AddToRwallNote } from '../components/AddToRwall'
import { CodeBlock } from '../components/CodeBlock'
import { DownloadButton } from '../components/DownloadButton'
import { Heading } from '../components/Heading'
import { Inline } from '../components/Inline'
import type { Addon, Widget, WidgetSetting } from '../content/types'
import {
  addons,
  builtInWidgets,
  type BuiltInWidget,
  buildCommands,
  enableToml,
  folderLayout,
  folderNotes,
  fullGuideNote,
  importSteps,
  makeYourOwn,
  shareNote,
  tomlExample,
  widgets,
  widgetsSince,
} from '../content/widgets'
import { seo } from '../lib/seo'

export const Route = createFileRoute('/widgets')({
  head: () =>
    seo('Widgets', 'RWall widgets: Notes, Piano, Clock, Savings and custom sandboxed WASM add-ons that sit on top of your live wallpaper. Add them in Settings or make your own.'),
  component: Widgets,
})

const TYPE_LABEL: Record<WidgetSetting['type'], string> = {
  text: 'text',
  switch: 'on / off',
  select: 'choice',
  zones: 'time zones',
}

const WIDGET_PILLARS = [
  {
    title: 'WASM sandbox',
    sub: 'No file access · isolated memory',
    icon: 'M12 3 5 6v6c0 4.5 3 8.2 7 9.5 4-1.3 7-5 7-9.5V6l-7-3Zm-2.5 9.2 1.8 1.8 3.7-3.7',
  },
  {
    title: 'Opt-in only',
    sub: 'Nothing pre-installed since v0.9.4',
    icon: 'M4 7h10M18 7h2M4 17h4M12 17h8M14 7a2 2 0 1 0 4 0 2 2 0 1 0-4 0M8 17a2 2 0 1 0 4 0 2 2 0 1 0-4 0',
  },
  {
    title: 'Drag & configure',
    sub: 'Place anywhere · live settings UI',
    icon: 'M5 9l-3 3 3 3M9 5l3-3 3 3M15 19l-3 3-3-3M19 9l3 3-3 3M2 12h20M12 2v20',
  },
] as const

const IMPORT_FLOW = [
  {
    num: '01',
    title: 'Get pack',
    sub: 'Get more or .zip download',
    icon: 'M12 4v11m0 0-4.5-4.5M12 15l4.5-4.5M5 19h14',
  },
  {
    num: '02',
    title: 'Settings · Widgets',
    sub: 'Import folder or .zip',
    icon: 'M3 3h8v8H3zM13 3h8v8h-8zM3 13h8v8H3zM17 13v8M13 17h8',
  },
  {
    num: '03',
    title: 'Switch on',
    sub: 'Drag & customize on desktop',
    icon: 'M12 2v10M6.4 6.4a8 8 0 1 0 11.2 0',
  },
] as const

function showDefault(s: WidgetSetting) {
  if (s.default === undefined) return '—'
  if (typeof s.default === 'boolean') return s.default ? 'on' : 'off'
  return s.default === '' ? '(empty)' : s.default
}

function SettingsTable({ w }: { w: Widget }) {
  return (
    <details className="tile-more">
      <summary>Settings ({w.settings.length})</summary>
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

function WidgetTile({ w }: { w: Widget }) {
  return (
    <article className="card theme-card spotlight" aria-labelledby={`w-${w.id}`}>
      <Thumb src={w.thumb ?? '/media/features/settings-widgets.webp'} name={w.name} />
      <div className="theme-body">
        <p className="meta mono-num">
          v{w.version} · {w.author} · WASM widget{w.draggable ? ' · draggable' : ''}
        </p>
        <h3 id={`w-${w.id}`}>{w.name}</h3>
        <p>{w.description}</p>
        <div className="theme-actions">
          <AddToRwall kind="widget" id={w.id} file={w.file} />
          <DownloadButton file={w.file} sizeBytes={w.sizeBytes} showMeta={false} label="Download .zip" />
        </div>
        <AddToRwallNote />
        {w.settings.length ? <SettingsTable w={w} /> : null}
      </div>
    </article>
  )
}

function AddonTile({ a }: { a: Addon }) {
  return (
    <article className="card theme-card spotlight" aria-labelledby={`a-${a.id}`}>
      <Thumb src={a.thumb} name={a.name} />
      <div className="theme-body">
        <p className="meta mono-num">
          v{a.version} · {a.author} · Built-in add-on · v{a.minVersion}+
        </p>
        <h3 id={`a-${a.id}`}>{a.name}</h3>
        <p>{a.description}</p>
        <div className="attach-flow compact" aria-label="How to enable Piano">
          <span className="attach-node">Get more</span>
          <span className="attach-sep" aria-hidden="true">→</span>
          <span className="attach-node">Widgets</span>
          <span className="attach-sep" aria-hidden="true">→</span>
          <span className="attach-node">Ctrl+Alt+P</span>
        </div>
        <div className="theme-actions">
          <DownloadButton file={a.file} sizeBytes={a.sizeBytes} showMeta={false} label="Download notes" />
        </div>
        <details className="tile-more">
          <summary>Manual install / pre-0.9.4</summary>
          <p className="note">
            Unzip into <code>piano-samples</code> next to <code>rwall.exe</code>, then enable <b>Show the piano tab</b>{' '}
            in Settings → Widgets → Piano.
          </p>
        </details>
      </div>
    </article>
  )
}

function BuiltInTile({ b }: { b: BuiltInWidget }) {
  return (
    <article className="card theme-card spotlight" aria-labelledby={`b-${b.id}`}>
      <Thumb src={b.thumb} name={b.name} />
      <div className="theme-body">
        <p className="meta mono-num">
          {b.author} · Built-in widget · draggable &amp; resizable
        </p>
        <h3 id={`b-${b.id}`}>{b.name}</h3>
        <p>{b.description}</p>
        <div className="attach-flow compact" aria-label={`How to enable ${b.name}`}>
          <span className="attach-node">Settings</span>
          <span className="attach-sep" aria-hidden="true">→</span>
          <span className="attach-node">{b.settingsPath}</span>
          <span className="attach-sep" aria-hidden="true">→</span>
          <span className="attach-node">{b.shortcut}</span>
        </div>
        {b.details.length ? (
          <details className="tile-more">
            <summary>How to use</summary>
            {b.details.map((line, i) => (
              <p key={i} className="note">{line}</p>
            ))}
          </details>
        ) : null}
      </div>
    </article>
  )
}

function Widgets() {
  const count = builtInWidgets.length + widgets.length + addons.length
  return (
    <div className="wrap page">
      <nav className="crumbs" aria-label="Breadcrumb">
        <Link to="/">Home</Link> <span aria-hidden="true">/</span> <span>Widgets</span>
      </nav>

      <header className="page-head">
        <p className="eyebrow">Widgets</p>
        <h1>Sandboxed extras on your desktop.</h1>
        <p className="meta mono-num">
          <span>Since v{widgetsSince}</span>
          <span className="sep" aria-hidden="true">·</span>
          <a href="#what">Architecture</a>
          <span className="sep" aria-hidden="true">·</span>
          <a href="#import">How to add</a>
          <span className="sep" aria-hidden="true">·</span>
          <a href="#make">Build your own</a>
        </p>

        {/* Visual Sandboxed Widget Architecture Diagram */}
        <div className="anatomy-strip" aria-label="How sandboxed RWall widgets run">
          <div className="anatomy-node">
            <span className="icon-well small" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <path d="M4 5h6l2 2h8v12H4V5Z" />
              </svg>
            </span>
            <div>
              <b>widget.toml + .wasm</b>
              <small className="mono-num">Manifest + compiled code</small>
            </div>
          </div>
          <span className="anatomy-op mono-num" aria-hidden="true">→</span>
          <div className="anatomy-node accent">
            <span className="icon-well small" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <path d="M12 3 5 6v6c0 4.5 3 8.2 7 9.5 4-1.3 7-5 7-9.5V6l-7-3Z" />
              </svg>
            </span>
            <div>
              <b>WASM Sandbox</b>
              <small className="mono-num">Isolated · 0 disk access</small>
            </div>
          </div>
          <span className="anatomy-op mono-num" aria-hidden="true">→</span>
          <div className="anatomy-node">
            <span className="icon-well small" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <rect x="2.5" y="4" width="19" height="13" rx="2" />
                <path d="M8 21h8M12 17v4" />
              </svg>
            </span>
            <div>
              <b>Desktop Layer</b>
              <small className="mono-num">Draggable over wallpaper</small>
            </div>
          </div>
        </div>
      </header>

      {count ? (
        <div className="grid themes">
          {builtInWidgets.map((b) => (
            <div key={b.id} id={`b-${b.id}-card`}>
              <BuiltInTile b={b} />
            </div>
          ))}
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

      <section className="reveal" aria-labelledby="what">
        <p className="eyebrow">Safety &amp; design</p>
        <Heading level={2} id="what" label="What a widget is">
          Isolated by design.
        </Heading>
        <ul className="pillar-grid3">
          {WIDGET_PILLARS.map((p) => (
            <li key={p.title} className="card pillar-card spotlight">
              <span className="icon-well" aria-hidden="true">
                <svg viewBox="0 0 24 24">
                  <path d={p.icon} />
                </svg>
              </span>
              <div>
                <b>{p.title}</b>
                <small>{p.sub}</small>
              </div>
            </li>
          ))}
        </ul>
      </section>

      <section className="reveal" aria-labelledby="import">
        <p className="eyebrow">Install</p>
        <Heading level={2} id="import" label="Add widgets">
          Add in 3 steps.
        </Heading>
        <ol className="flow-cards3">
          {IMPORT_FLOW.map((st) => (
            <li key={st.num} className="card flow-card spotlight">
              <span className="icon-well" aria-hidden="true">
                <svg viewBox="0 0 24 24">
                  <path d={st.icon} />
                </svg>
              </span>
              <div>
                <span className="kicker-meta mono-num">{st.num}</span>
                <b>{st.title}</b>
                <small>{st.sub}</small>
              </div>
            </li>
          ))}
        </ol>
        <details className="fold install-more">
          <summary>
            <span>Manual import &amp; wallpaper.toml config</span>
          </summary>
          <ol className="plain-steps">
            {importSteps.map((s, i) => (
              <li key={i}>
                <Inline text={s} />
              </li>
            ))}
          </ol>
          <CodeBlock code={enableToml} />
        </details>
      </section>

      <section className="reveal" aria-labelledby="make">
        <p className="eyebrow">Developers</p>
        <Heading level={2} id="make" label="Make your own">
          Build a WASM widget.
        </Heading>
        <div className="anatomy-strip" aria-label="Widget folder structure">
          <div className="anatomy-node">
            <span className="icon-well small" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <path d="M4 5h6l2 2h8v12H4V5Z" />
              </svg>
            </span>
            <div>
              <b>my-widget/</b>
              <small className="mono-num">Folder name = id</small>
            </div>
          </div>
          <span className="anatomy-op mono-num" aria-hidden="true">→</span>
          <div className="anatomy-node">
            <span className="icon-well small" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <path d="M14 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9l-6-6Z" />
              </svg>
            </span>
            <div>
              <b>widget.toml</b>
              <small className="mono-num">Metadata &amp; settings UI</small>
            </div>
          </div>
          <span className="anatomy-op mono-num" aria-hidden="true">+</span>
          <div className="anatomy-node accent">
            <span className="icon-well small" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <path d="M12 3 4 7.5v9L12 21l8-4.5v-9L12 3Z" />
              </svg>
            </span>
            <div>
              <b>widget.wasm</b>
              <small className="mono-num">Rust → wasm32 target</small>
            </div>
          </div>
        </div>

        <details className="fold install-more">
          <summary>
            <span>Folder layout, widget.toml example &amp; build commands</span>
          </summary>
          <CodeBlock code={folderLayout} />
          <ul className="plain-steps">
            {folderNotes.map((n, i) => (
              <li key={i}>
                <Inline text={n} />
              </li>
            ))}
          </ul>
          <CodeBlock code={tomlExample} />
          {makeYourOwn.map((p, i) => (
            <p key={i} className="note">
              <Inline text={p} />
            </p>
          ))}
          <CodeBlock code={buildCommands} />
          <p className="note">
            <Inline text={shareNote} /> <Inline text={fullGuideNote} />
          </p>
        </details>
      </section>
    </div>
  )
}
