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

/** How long each thing is kept. */
const kept = [
  ['The anonymous counts', 'Kept to compare over time. They can\'t point to any person.'],
  ['The server\'s technical log', '14 days, then deleted automatically.'],
  ['The app\'s daily update check', 'Not stored at all.'],
  ['Your settings, pictures and added themes', 'On your PC only, until you delete them. Uninstalling keeps your settings, so a reinstall remembers them.'],
] as const

/** The numbered sections, for the "On this page" list. */
const SECTIONS = [
  ['website', '1. This website'],
  ['numbers', '2. Public numbers'],
  ['cookies', '3. Cookies'],
  ['app', '4. The RWall app'],
  ['sharing', '5. Who we share with'],
  ['keep', '6. How long we keep it'],
  ['rights', '7. Your choices'],
  ['children', '8. Children'],
  ['safe', '9. Why RWall is safe to install'],
  ['changes', '10. Changes to this page'],
  ['contact', '11. Questions'],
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
            <b>Every update is checked</b> before RWall installs it, so a fake or changed file is refused.
          </li>
          <li>
            <b>Every theme and widget is approved by a person</b> before it's listed.
          </li>
        </ul>
      </section>

      <nav className="toc" aria-label="On this page">
        <p className="toc-title">On this page</p>
        <ol>
          {SECTIONS.map(([id, title]) => (
            <li key={id}>
              <a href={`#${id}`}>{title}</a>
            </li>
          ))}
        </ol>
      </nav>

      <section className="prose" aria-labelledby="website">
        <Heading level={2} id="website" label="This website">
          1. This website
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
        <Heading level={2} id="numbers" label="Public numbers">
          2. Public numbers
        </Heading>
        <p>
          We use the counts to decide what to make next: which themes to add, which pages to improve. Once there are
          enough of them to be meaningful, we will put them on this site for everyone to see: totals like downloads per
          theme and visits per page. Only totals are ever shown, never a single visit.
        </p>
      </section>

      <section className="prose" aria-labelledby="cookies">
        <Heading level={2} id="cookies" label="Cookies">
          3. Cookies
        </Heading>
        <p>This site uses no cookies. Your browser keeps only two small things for it, and they never leave your browser:</p>
        <ul>
          <li>
            <b>Your light or dark choice</b>, if you picked one, so the site remembers it. Pick Auto again and it's gone.
          </li>
          <li>
            <b>The random visit number</b> from section 1. It's forgotten as soon as you close the tab.
          </li>
        </ul>
      </section>

      <section className="prose" aria-labelledby="app">
        <Heading level={2} id="app" label="The RWall app">
          4. The RWall app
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

      <section className="prose" aria-labelledby="sharing">
        <Heading level={2} id="sharing" label="Who we share with">
          5. Who we share with
        </Heading>
        <p>
          Nobody. We don't sell, rent or hand over the counts or anything else. Only two services help us run things,
          and they only do their job:
        </p>
        <ul>
          <li>
            <b>Cloudflare</b> delivers this website and the downloads quickly, and tells our counter which country a
            visit comes from.
          </li>
          <li>
            <b>Our own server</b>, rented from a hosting company, runs the website and stores the counts.
          </li>
        </ul>
        <p>The outside services the app talks to (weather, time) are listed in section 4.</p>
      </section>

      <section className="prose" aria-labelledby="keep">
        <Heading level={2} id="keep" label="How long we keep it">
          6. How long we keep it
        </Heading>
        <div className="table-wrap">
          <table className="cards">
            <thead>
              <tr>
                <th>What</th>
                <th>How long</th>
              </tr>
            </thead>
            <tbody>
              {kept.map(([what, long]) => (
                <tr key={what}>
                  <td data-label="What">{what}</td>
                  <td data-label="How long">{long}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      <section className="prose" aria-labelledby="rights">
        <Heading level={2} id="rights" label="Your choices">
          7. Your choices
        </Heading>
        <p>
          The counts don't know who you are, so there is no file about you that we could show you or delete. Instead,
          you choose what happens:
        </p>
        <ul>
          <li>
            <b>Don't be counted:</b> switch on Do Not Track or Global Privacy Control in your browser (section 1).
          </li>
          <li>
            <b>Keep the app offline:</b> switch off any connection in its table (section 4). The wallpaper keeps
            running.
          </li>
          <li>
            <b>Remove everything from your PC:</b> uninstall RWall, then delete the folder{' '}
            <code>%LOCALAPPDATA%\Programs\rwall</code>.
          </li>
          <li>
            <b>Ask us anything</b> about your privacy (section 11).
          </li>
        </ul>
      </section>

      <section className="prose" aria-labelledby="children">
        <Heading level={2} id="children" label="Children">
          8. Children
        </Heading>
        <p>
          RWall is fine for all ages. We don't collect personal information from anyone, children included, and there
          are no accounts to sign up for.
        </p>
      </section>

      <section className="prose" aria-labelledby="safe">
        <Heading level={2} id="safe" label="Why RWall is safe to install">
          9. Why RWall is safe to install
        </Heading>
        <ul className="safe-list">
          <li>
            <b>Updates come with a seal.</b> Every new version of RWall carries a kind of seal that only its maker can
            make. Before updating, RWall checks the seal. If anyone changed the file on the way, the seal doesn't
            match and RWall won't install it.
          </li>
          <li>
            <b>Nothing happens without your click.</b> RWall never installs an update, or adds a theme or a widget,
            until you press the button yourself.
          </li>
          <li>
            <b>A person approves every theme and widget.</b> Nothing appears in the list on this website or in
            RWall's Get more page until the RWall team has looked at it and said yes. Nobody can add one to the list
            by themselves.
          </li>
          <li>
            <b>Themes and widgets are checked too.</b> Before adding one, RWall makes sure it is exactly the file
            listed on this website, nothing more and nothing different.
          </li>
          <li>
            <b>It stays in its own corner.</b> RWall installs only for you, in your own folder. It doesn't ask for the
            password that lets programs change all of Windows, and it can't touch other people on the same PC.
          </li>
          <li>
            <b>Easy to remove.</b> Open Windows Settings → Apps, find RWall and click Uninstall. Your normal
            wallpaper comes back. Your settings are kept in case you come back (section 7 says how to delete them).
          </li>
        </ul>
        <details className="tech-details">
          <summary>For technical readers</summary>
          <ul>
            <li>
              The update file (<code>/update/latest.json</code>) is signed with an Ed25519 key (minisign format). The
              public key is built into RWall, and the private key never leaves its maker. RWall checks the signature,
              then the installer's size and SHA-256, before running it.
            </li>
            <li>A released installer is never replaced, so its SHA-256 on the release page always stays the same.</li>
            <li>
              Theme and widget packs are checked against <code>catalog.json</code>: allowed hosts only, the exact size
              and SHA-256, and every file in the zip is checked before the pack is added.
            </li>
            <li>
              The installer runs with <code>PrivilegesRequired=lowest</code> (no UAC prompt) and installs to{' '}
              <code>%LOCALAPPDATA%\Programs\rwall</code>.
            </li>
          </ul>
        </details>
      </section>

      <section className="prose" aria-labelledby="changes">
        <Heading level={2} id="changes" label="Changes to this page">
          10. Changes to this page
        </Heading>
        <p>
          If we ever start collecting something new, this page changes first, with a new date at the top, and the
          release notes say so.
        </p>
      </section>

      <section className="prose" aria-labelledby="contact">
        <Heading level={2} id="contact" label="Questions">
          11. Questions
        </Heading>
        <p>
          Ask anything on Telegram:{' '}
          <a href={TELEGRAM.url} rel="noopener">
            {TELEGRAM.handle}
          </a>
          .
        </p>
      </section>
    </div>
  )
}
