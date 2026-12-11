import { createFileRoute, Link } from '@tanstack/react-router'
import { Heading } from '../components/Heading'
import { seo } from '../lib/seo'

const UPDATED = '28 November 2026'
const TELEGRAM = { handle: '@sothy_l', url: 'https://t.me/sothy_l' }

export const Route = createFileRoute('/privacy')({
  head: () =>
    seo(
      'Privacy',
      'What RWall and this website collect (anonymous counts only, no cookies, no accounts), what the app connects to and why, and how RWall keeps its downloads safe.',
    ),
  component: Privacy,
})

const PROMISES = [
  { title: 'Zero accounts', sub: 'No login, no email, no user ID', icon: 'M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M9 7a4 4 0 1 0 0 8 4 4 0 0 0 0-8ZM18 8l4 4m0-4-4 4' },
  { title: 'Zero cookies', sub: 'No cross-site tracking or ads', icon: 'M12 3a9 9 0 1 0 9 9 4 4 0 0 1-4-4 4 4 0 0 1-5-5ZM9 10h.01M15 15h.01M9 15h.01' },
  { title: 'Zero app telemetry', sub: 'Desktop app counts nothing at all', icon: 'M3 3l18 18M9 9v10M15 15v4M15 5v4' },
  { title: 'Local-only files', sub: 'Settings & images stay on your PC', icon: 'M4 5h6l2 2h8v12H4V5Z' },
  { title: 'Signed updates', sub: 'Ed25519 + SHA-256 checked before install', icon: 'M12 3 5 6v6c0 4.5 3 8.2 7 9.5 4-1.3 7-5 7-9.5V6l-7-3Zm-2.5 9.2 1.8 1.8 3.7-3.7' },
  { title: 'Human-approved packs', sub: 'Every theme & widget manually checked', icon: 'M9 12l2 2 4-4M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18Z' },
] as const

const SAFE_FLOW = [
  { num: '01', title: 'Ed25519 seal', sub: 'Signature checked against built-in key', icon: 'M12 3 5 6v6c0 4.5 3 8.2 7 9.5 4-1.3 7-5 7-9.5V6l-7-3Z' },
  { num: '02', title: 'SHA-256 hash', sub: 'Exact byte size & checksum verified', icon: 'M4 7h16M4 12h16M4 17h10' },
  { num: '03', title: 'User folder only', sub: 'No UAC / admin password needed', icon: 'M4 5h6l2 2h8v12H4V5Z' },
  { num: '04', title: 'Clean uninstall', sub: 'Standard Windows Settings → Apps', icon: 'M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14' },
] as const

const counted = [
  ['Event', 'page view, theme preview, download', 'See what people actually use'],
  ['Target', '/themes, enchanted-forest, setup.exe', 'Popular themes & pages'],
  ['Time slot', 'dawn, day, dusk or night', 'Favorite look on theme cards'],
  ['Source', 'reddit.com, facebook.com or t.me (site only)', 'Where visitors find RWall'],
  ['Country', '2-letter code (Cloudflare)', 'Regional usage overview'],
  ['Device type', 'phone, tablet or desktop', 'Layout & responsiveness'],
  ['Tab session', 'Random ID cleared on tab close', 'Avoid counting double-clicks'],
] as const

const connections = [
  ['rwall.lorsothy.app', 'Daily latest-version check & Get more catalog', 'Plain "RWall" header only (no ID/version)', 'Settings → About → Updates'],
  ['s3.lorsothy.app', 'Downloads update or pack after you click', 'File name only', 'Only runs on click'],
  ['Open-Meteo', 'Live weather for your chosen city', 'City once, then coordinates', 'Settings → Weather → Live weather'],
  ['aviationweather.gov', 'Optional nearest airport METAR', 'Airport code (e.g. VDPP)', 'Set airport to "off"'],
  ['NTP / Time servers', 'Accurate sun & day-blend clock', 'Nothing or timezone name', 'System time sync'],
  ['Widget HTTPS host', 'Only if you install a live-data widget', 'Declared host + widget setting', 'Disable or remove widget'],
] as const

const kept = [
  ['Anonymous site counts', 'Kept in aggregate (never tied to a person)'],
  ['Web server technical log', 'Auto-deleted after 14 days'],
  ['App daily update check', 'Not logged or stored at all'],
  ['Your settings & themes', 'On your PC only (wallpaper.toml)'],
] as const

function Privacy() {
  return (
    <div className="wrap page privacy-page">
      <nav className="crumbs" aria-label="Breadcrumb">
        <Link to="/">Home</Link> <span aria-hidden="true">/</span> <span>Privacy</span>
      </nav>

      <header className="page-head">
        <p className="eyebrow">Privacy &amp; safety</p>
        <h1>Almost nothing collected. Zero app telemetry.</h1>
        <p className="meta mono-num">
          <span>Updated {UPDATED}</span>
          <span className="sep" aria-hidden="true">·</span>
          <a href="#app">App connections</a>
          <span className="sep" aria-hidden="true">·</span>
          <a href="#website">Site counts</a>
          <span className="sep" aria-hidden="true">·</span>
          <a href="#safe">Install safety</a>
          <span className="sep" aria-hidden="true">·</span>
          <a href="#contact">Contact</a>
        </p>
      </header>

      {/* Visual 6-Card Promise Matrix */}
      <section aria-labelledby="short">
        <Heading level={2} id="short">
          At a glance
        </Heading>
        <ul className="promise-grid">
          {PROMISES.map((p) => (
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

      {/* Visual App Connection Map */}
      <section className="reveal" aria-labelledby="app">
        <p className="eyebrow">Desktop app</p>
        <Heading level={2} id="app" label="The RWall app">
          What the app connects to (all opt-out)
        </Heading>

        <div className="anatomy-strip" aria-label="RWall desktop app network boundary">
          <div className="anatomy-node accent">
            <span className="icon-well small" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <rect x="2.5" y="4" width="19" height="13" rx="2" />
                <path d="M8 21h8M12 17v4" />
              </svg>
            </span>
            <div>
              <b>Your PC</b>
              <small className="mono-num">wallpaper.toml stays local</small>
            </div>
          </div>
          <span className="anatomy-op mono-num" aria-hidden="true">→</span>
          <div className="anatomy-node">
            <span className="icon-well small" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <path d="M12 3v12m0 0-4-4m4 4 4-4M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2" />
              </svg>
            </span>
            <div>
              <b>Updates &amp; Catalog</b>
              <small className="mono-num">rwall / s3.lorsothy.app</small>
            </div>
          </div>
          <span className="anatomy-op mono-num" aria-hidden="true">+</span>
          <div className="anatomy-node">
            <span className="icon-well small" aria-hidden="true">
              <svg viewBox="0 0 24 24">
                <path d="M7 17a4 4 0 0 1-.4-8A5.5 5.5 0 0 1 17 8.2a3.5 3.5 0 0 1 .5 6.8" />
              </svg>
            </span>
            <div>
              <b>Weather &amp; Time</b>
              <small className="mono-num">Open-Meteo · METAR · NTP</small>
            </div>
          </div>
        </div>

        <div className="table-wrap" style={{ marginTop: 18 }}>
          <table className="cards">
            <thead>
              <tr>
                <th>Service</th>
                <th>Purpose</th>
                <th>Sent</th>
                <th>Turn off</th>
              </tr>
            </thead>
            <tbody>
              {connections.map(([to, why, sends, off]) => (
                <tr key={to}>
                  <td data-label="Service"><code>{to}</code></td>
                  <td data-label="Purpose">{why}</td>
                  <td data-label="Sent">{sends}</td>
                  <td data-label="Turn off">{off}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      {/* Visual Safety & Verification Pipeline */}
      <section className="reveal" aria-labelledby="safe">
        <p className="eyebrow">Security</p>
        <Heading level={2} id="safe" label="Why RWall is safe to install">
          Verified before it runs.
        </Heading>

        <ol className="flow-cards4">
          {SAFE_FLOW.map((st) => (
            <li key={st.num} className="card flow-card spotlight">
              <span className="icon-well small" aria-hidden="true">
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
            <span>Cryptographic &amp; installer details</span>
          </summary>
          <ul className="plain-steps">
            <li>
              <code>/update/latest.json</code> is signed with Ed25519 (minisign). RWall checks the signature, exact size,
              and SHA-256 before running an update.
            </li>
            <li>
              Theme and widget packs are validated against <code>catalog.json</code> (allowed host, exact SHA-256, safe zip
              entries).
            </li>
            <li>
              Installs per-user with <code>PrivilegesRequired=lowest</code> into <code>%LOCALAPPDATA%\Programs\rwall</code>.
            </li>
          </ul>
        </details>
      </section>

      {/* Website Anonymous Counter & Retention */}
      <section className="reveal" aria-labelledby="website">
        <p className="eyebrow">This website</p>
        <Heading level={2} id="website" label="This website">
          Anonymous site counts &amp; opt-out
        </Heading>

        <div className="grid two" style={{ marginBottom: 18 }}>
          <div className="card compact-policy-card">
            <h3>Never collected</h3>
            <ul className="plain-steps">
              <li>No names, emails, or accounts</li>
              <li>No stored IP addresses or browser fingerprints</li>
              <li>No cookies, third-party trackers, or ad networks</li>
              <li>Honors <b>Do Not Track</b> &amp; <b>Global Privacy Control</b></li>
            </ul>
          </div>
          <div className="card compact-policy-card" id="keep">
            <h3>Retention</h3>
            <ul className="plain-steps">
              {kept.map(([what, long]) => (
                <li key={what}>
                  <b>{what}:</b> {long}
                </li>
              ))}
            </ul>
          </div>
        </div>

        <details className="fold">
          <summary>
            <span>Exact fields counted by this website</span>
            <small className="mono-num">{counted.length} fields</small>
          </summary>
          <div className="table-wrap" style={{ marginTop: 12 }}>
            <table className="cards">
              <thead>
                <tr>
                  <th>Field</th>
                  <th>Example</th>
                  <th>Purpose</th>
                </tr>
              </thead>
              <tbody>
                {counted.map(([what, ex, why]) => (
                  <tr key={what}>
                    <td data-label="Field">{what}</td>
                    <td data-label="Example"><code>{ex}</code></td>
                    <td data-label="Purpose">{why}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </details>

        <details className="fold" style={{ marginTop: 10 }}>
          <summary>
            <span>Full policy notes (cookies, sharing, children &amp; removal)</span>
          </summary>
          <ul className="plain-steps" id="rights">
            <li>
              <b>Local browser storage:</b> only your Light/Dark theme preference and a tab-only random visit ID cleared
              when you close the tab.
            </li>
            <li>
              <b>Infrastructure:</b> served via Cloudflare and our own rented server; data is never sold or shared with
              advertisers.
            </li>
            <li>
              <b>Full PC removal:</b> uninstall from Windows Settings → Apps, then delete{' '}
              <code>%LOCALAPPDATA%\Programs\rwall</code>.
            </li>
            <li>
              <b>All ages:</b> no accounts or personal data collected from anyone, including children.
            </li>
          </ul>
        </details>
      </section>

      {/* Contact */}
      <section className="card make-send" id="contact" aria-labelledby="contact-h" style={{ marginTop: 32 }}>
        <div>
          <p className="kicker-meta mono-num">Questions</p>
          <h2 id="contact-h" style={{ margin: '4px 0 0', fontSize: 20 }}>
            Ask anything about privacy or safety.
          </h2>
        </div>
        <a className="btn primary" href={TELEGRAM.url} target="_blank" rel="noopener noreferrer">
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M21 4 3 11l6 2 2 6 3-4 5 4 2-15zM9 13l9-6" />
          </svg>
          Telegram {TELEGRAM.handle}
        </a>
      </section>
    </div>
  )
}
