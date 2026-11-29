// RWall's installer is not code-signed yet (a certificate costs money every year), so browsers
// and Windows SmartScreen warn about it. This says how to keep and run it, and how to check it.

const REPO = 'https://github.com/Xsothy/rwall'

/** "Windows warned you?" help under an installer download. */
export function UnsignedHelp({ file, sha256 }: { file: string; sha256?: string }) {
  const version = /rwall-setup-(.+)\.exe$/.exec(file)?.[1]
  return (
    <details className="tech-details unsigned-help">
      <summary>Browser or Windows says it's unsafe?</summary>
      <p>
        RWall is free and open source, but its installer is not signed yet, so Windows doesn't know it. That's why you
        see a warning. It's safe to keep:
      </p>
      <ol>
        <li>
          <b>Edge:</b> click <b>…</b> next to the download → <b>Keep</b> → <b>Show more</b> → <b>Keep anyway</b>.
        </li>
        <li>
          <b>Chrome:</b> open the downloads list and click <b>Keep</b> (or <b>Download suspicious file</b>).
        </li>
        <li>
          <b>"Windows protected your PC":</b> click <b>More info</b> → <b>Run anyway</b>.
        </li>
      </ol>
      <p>
        Coming soon: RWall's Windows releases will be signed for free by{' '}
        <a href="https://signpath.org" rel="noopener">
          SignPath Foundation
        </a>{' '}
        (<a href={`${REPO}/blob/main/CODE_SIGNING_POLICY.md`} rel="noopener">code signing policy</a>), and this warning
        will fade.
      </p>
      {version ? (
        <p>
          Or get the same file from{' '}
          <a href={`${REPO}/releases/tag/v${version}`} rel="noopener">
            GitHub Releases
          </a>
          , and read the <a href={REPO} rel="noopener">source code</a>.
        </p>
      ) : null}
      {sha256 ? (
        <p>
          To check the file, run <code>{`Get-FileHash $HOME\\Downloads\\${file}`}</code> in PowerShell. It should print{' '}
          <code className="hash">{sha256}</code>
        </p>
      ) : null}
    </details>
  )
}
