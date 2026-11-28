import { createFileRoute, Link } from '@tanstack/react-router'
import { Heading } from '../components/Heading'
import { seo } from '../lib/seo'

// Written from what the code does (2026-11-28): apps/site/src/lib/track.ts and server/stats (the
// website's counting), crates/update, crates/packs and getmore.rs (update check, Get more),
// crates/core/src/weather.rs (Open-Meteo, aviationweather.gov), crates/desktop/src/nettime.rs
// (time servers), and the nginx config on the server. Change this page when any of those change.
const UPDATED = '28 November 2026'

export const Route = createFileRoute('/privacy')({
  head: () =>
    seo(
      'Privacy',
      'What RWall and this website collect (anonymous counts only, no cookies, no accounts), what the app connects to and why, and how RWall keeps its downloads safe.',
    ),
  component: Privacy,
})

const TELEGRAM = { handle: '@sothy_l', url: 'https://t.me/sothy_l' }

/** What one counted event holds. */
const counted = [
  ['What happened', 'a page was opened, a theme was looked at or tried live, a file was downloaded', 'to know which pages and themes people like'],
  ['Which page, theme or file', '/themes, enchanted-forest, rwall-setup-0.9.1.exe', 'the same'],
  ['The time of day picked on a theme', 'dawn, day, dusk or night', 'to see which look people choose'],
  ['The site that linked here', 'reddit.com (only the site name, never the full address)', 'to know how people find RWall'],
  ['Your country', 'KH (two letters, from Cloudflare)', 'to know where RWall is used'],
  ['The kind of device', 'phone, tablet or desktop', 'to make the site work well on each'],
  ['A random visit number', 'made in your browser tab, forgotten when you close the tab', 'so one visit counts once, not once per click'],
] as const

/** Everything the RWall app connects to. */
const connections = [
  ['rwall.lorsothy.app', 'Once a day: the small file that says which version is newest. When you open Get more: the list of themes and widgets.', 'Nothing about you. No version, no ID, no cookies. The daily update check is not even logged.', 'Settings → About → Updates → "Check for updates"'],
  ['s3.lorsothy.app', 'Downloads an update or a theme, only after you click Update or Add.', 'The file name.', 'Just don\'t click'],
  ['Open-Meteo', 'The weather for the city you typed.', 'Your city name once, then its map position.', 'Settings → Weather → "Live weather"'],
  ['aviationweather.gov', 'The weather report of the nearest airport, which is more up to date.', 'The airport code, like VDPP.', 'Set the airport to "off"'],
  ['Time servers (Cloudflare, Google, pool.ntp.org, Microsoft, timeapi.io)', 'The exact time, so the sun and the day blend line up even when your PC clock is wrong.', 'Nothing, or only your time zone name, like Asia/Phnom_Penh.', 'n/a'],
  ['A widget\'s own address', 'Only if you add a widget that shows live data: the one https address that widget names.', 'A key, if you typed one in that widget\'s settings, sent only to that address.', 'Don\'t add the widget, or switch it off'],
] as const

function Privacy() {
  return (
    <div className="wrap page narrow privacy-page">
      <nav className="crumbs" aria-label="Breadcrumb">
        <Link to="/">Home</Link> <span aria-hidden="true">/</span> <span>Privacy</span>
      </nav>
      <header className="page-head">
        <p className="eyebrow">Privacy &amp; safety</p>
        <h1>What RWall knows about you: almost nothing.</h1>
        <p className="lede">
          No accounts, no cookies, no ads, nothing sold. This website counts visits anonymously, and the RWall app
          counts nothing at all. Below is everything, in plain words.
        </p>
        <p className="note">Last changed {UPDATED}.</p>
      </header>

      <section className="prose" aria-labelledby="short">
        <Heading level={2} id="short">
          The short version
        </Heading>
        <ul>
          <li>
            <b>The website</b> counts which pages, themes and downloads people use. The counts can't tell who you are.
          </li>
          <li>
            <b>The RWall app</b> sends no usage data. It only goes online for the weather, the time, updates and themes
            you ask for.
          </li>
          <li>
            <b>Your settings and pictures</b> stay on your PC.
          </li>
          <li>
            <b>We will show the numbers</b> on this site once they are big enough to mean something.
          </li>
          <li>
            <b>Every update is signed and checked</b> before RWall installs it.
          </li>
        </ul>
      </section>

      <section className="prose" aria-labelledby="website">
        <Heading level={2} id="website">
          This website
        </Heading>
        <h3>What we count</h3>
        <p>When you open a page, look at a theme or download something, the site sends one small note to our own server. This is all it holds:</p>
        <div className="table-wrap">
          <table className="cards">
            <thead>
              <tr>
                <th>What</th>
                <th>Example</th>
                <th>Why</th>
              </tr>
            </thead>
            <tbody>
              {counted.map(([what, ex, why]) => (
                <tr key={what}>
                  <td data-label="What">{what}</td>
                  <td data-label="Example">{ex}</td>
                  <td data-label="Why">{why}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <h3>What we never collect</h3>
        <ul>
          <li>Your name, email or any account: there are none.</li>
          <li>Your IP address or your browser details: our counter never stores them.</li>
          <li>Cookies or anything that follows you to other sites.</li>
          <li>Ads, trackers from other companies, or data sold to anyone.</li>
        </ul>
        <h3 id="opt-out">Don't want to be counted?</h3>
        <p>
          Switch on <b>Do Not Track</b> or <b>Global Privacy Control</b> in your browser. The site checks for them and
          then sends nothing at all. Everything still works the same.
        </p>
        <h3>The server's own log</h3>
        <p>
          Like almost every website, our web server keeps a short technical log of page requests (time, page, browser,
          address), only to fix problems and stop abuse. It is deleted after 14 days. The counter and the app's daily update
          check are not in this log. The site and downloads are delivered through Cloudflare, which handles the
          connection like any web host.
        </p>
      </section>

      <section className="prose" aria-labelledby="numbers">
        <Heading level={2} id="numbers">
          Public numbers
        </Heading>
        <p>
          We use the counts to decide what to make next: which themes to add, which pages to improve. Once there are
          enough of them to be meaningful, we will put them on this site for everyone to see: totals like downloads per
          theme and visits per page. Only totals are ever shown, never a single visit.
        </p>
      </section>

      <section className="prose" aria-labelledby="app">
        <Heading level={2} id="app">
          The RWall app
        </Heading>
        <p>
          RWall doesn't count anything about how you use it, and doesn't send your settings, your pictures or anything
          about your PC anywhere. Your settings live in one file, <code>wallpaper.toml</code>, in RWall's folder on your
          PC.
        </p>
        <p>It goes online only for these, and each one can be switched off:</p>
        <div className="table-wrap">
          <table className="cards">
            <thead>
              <tr>
                <th>Connects to</th>
                <th>When and why</th>
                <th>What it sends</th>
                <th>To stop it</th>
              </tr>
            </thead>
            <tbody>
              {connections.map(([to, why, sends, off]) => (
                <tr key={to}>
                  <td data-label="Connects to">{to}</td>
                  <td data-label="When and why">{why}</td>
                  <td data-label="What it sends">{sends}</td>
                  <td data-label="To stop it">{off}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <p>
          Requests to our own servers carry the plain name <code>RWall</code> and nothing else: no version, no ID, no
          cookies. RWall never sends cookies or an ID to anyone. Open-Meteo, aviationweather.gov and the time servers are separate services with their own privacy
          rules.
        </p>
      </section>

      <section className="prose" aria-labelledby="safe">
        <Heading level={2} id="safe">
          Why RWall is safe to install
        </Heading>
        <ul>
          <li>
            <b>Signed updates.</b> Each new version is signed with a private key that only the maker of RWall holds.
            RWall checks the signature and the file's checksum before it installs anything. A changed or fake file is
            refused.
          </li>
          <li>
            <b>Files are never swapped.</b> A version's installer is never replaced after release, so a file you
            downloaded once always matches its checksum on the release page.
          </li>
          <li>
            <b>It asks first.</b> RWall never downloads a theme or widget, or installs an update, until you click.
          </li>
          <li>
            <b>Every theme and widget is checked:</b> its size, its checksum and every file in it, before it's added.
          </li>
          <li>
            <b>No admin rights needed.</b> RWall installs for your user only, into your own folder, and doesn't
            touch other people's accounts.
          </li>
          <li>
            <b>Easy to remove.</b> Uninstall it from Windows Settings → Apps. Your normal wallpaper comes back.
          </li>
        </ul>
      </section>

      <section className="prose" aria-labelledby="contact">
        <Heading level={2} id="contact">
          Questions or changes
        </Heading>
        <p>
          Ask anything on Telegram:{' '}
          <a href={TELEGRAM.url} rel="noopener">
            {TELEGRAM.handle}
          </a>
          . If what we collect ever changes, this page changes first, with a new date at the top.
        </p>
      </section>
    </div>
  )
}
