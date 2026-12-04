import { Link } from '@tanstack/react-router'
import { site } from '../content/site'
import { SectionLink } from './SectionLink'

export function SiteFooter() {
  return (
    <footer className="site-footer">
      <div className="wrap footer-row">
        <div className="footer-brand">
          <span className="brand-mark" aria-hidden="true" />
          <span>
            <b>{site.name}</b> · {site.expanded} · {site.platform}
          </span>
        </div>
        <nav aria-label="Footer">
          <Link to="/features">Features</Link>
          <Link to="/origin">Origin</Link>
          <SectionLink id="install">Install</SectionLink>
          <Link to="/releases">Releases</Link>
          <Link to="/themes">Themes</Link>
          <Link to="/widgets">Widgets</Link>
          <Link to="/roadmap">Roadmap</Link>
          <SectionLink to="/origin" id="sources">Sources &amp; credits</SectionLink>
          <Link to="/privacy">Privacy</Link>
          <a href="https://github.com/Xsothy/rwall" rel="noopener">GitHub</a>
          <a href="https://github.com/Xsothy/rwall/issues" rel="noopener">Report a bug</a>
          <a href="https://github.com/Xsothy/rwall#licence" rel="noopener">Licence</a>
        </nav>
      </div>
      <p className="wrap footer-note">
        This site counts anonymous visits, theme views and downloads. No cookies, no personal data, and nothing
        is counted when your browser asks not to be tracked.{' '}
        <Link to="/privacy">How we count, and what RWall connects to</Link>.
      </p>
    </footer>
  )
}
