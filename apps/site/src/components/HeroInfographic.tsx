/**
 * Lightweight inline SVG infographic visualizing RWall's core value proposition:
 * Still picture + Painted mask → 1 Rust GPU pass → Living desktop.
 *
 * Uses a 1060px desktop viewBox matching the page container width with generous
 * horizontal padding inside each node so mono captions never overflow their bounds.
 */
export function HeroInfographic() {
  return (
    <div
      className="hero-infographic"
      role="img"
      aria-label="RWall turns one still picture and a painted color mask into a living day-cycle and weather desktop in a single 2.4 millisecond Rust GPU pass using 4.9 percent GPU."
    >
      {/* Desktop / tablet horizontal flow */}
      <svg className="hero-svg-desktop" viewBox="0 0 1060 74" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
        {/* Node 1: Still Picture */}
        <g transform="translate(0, 5)">
          <rect x="0.5" y="0.5" width="226" height="63" rx="13" fill="var(--panel)" stroke="var(--line)" />
          <rect x="12" y="12.5" width="38" height="38" rx="9" fill="var(--sunk)" stroke="var(--line)" />
          <rect x="17" y="18.5" width="28" height="26" rx="4" fill="var(--band-day)" fillOpacity="0.18" stroke="var(--sun-text)" strokeWidth="1.4" />
          <circle cx="24" cy="25" r="2.2" fill="var(--sun)" />
          <path d="M18 40.5l6.5-7 5 4.8 4.5-4.8 10 7" stroke="var(--sun-text)" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" />
          <text x="60" y="29" fill="var(--ink)" fontSize="13.5" fontWeight="700" fontFamily="var(--f-display)">
            Still picture
          </text>
          <text x="60" y="45.5" fill="var(--muted)" fontSize="11" fontFamily="var(--f-mono)">
            4 times of day
          </text>
        </g>

        {/* Plus operator */}
        <g transform="translate(242, 36.5)">
          <path d="M-5.5 0h11M0-5.5v11" stroke="var(--sun-text)" strokeWidth="2" strokeLinecap="round" />
        </g>

        {/* Node 2: Painted Color Mask */}
        <g transform="translate(258, 5)">
          <rect x="0.5" y="0.5" width="238" height="63" rx="13" fill="var(--panel)" stroke="var(--line)" />
          <rect x="12" y="12.5" width="38" height="38" rx="9" fill="var(--sunk)" stroke="var(--line)" />
          <rect x="19" y="19.5" width="10" height="10" rx="2.5" fill="#e04848" />
          <rect x="33" y="19.5" width="10" height="10" rx="2.5" fill="#2dc5c5" />
          <rect x="19" y="33.5" width="10" height="10" rx="2.5" fill="#39b859" />
          <rect x="33" y="33.5" width="10" height="10" rx="2.5" fill="#3f76e6" />
          <text x="60" y="29" fill="var(--ink)" fontSize="13.5" fontWeight="700" fontFamily="var(--f-display)">
            Painted mask
          </text>
          <text x="60" y="45.5" fill="var(--muted)" fontSize="11" fontFamily="var(--f-mono)">
            Water · Trees · Wind
          </text>
        </g>

        {/* Flow Arrow 1 */}
        <g transform="translate(505, 36.5)">
          <path d="M0 0h20m-5-5 5 5-5 5" stroke="var(--faint)" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round" />
        </g>

        {/* Node 3: Rust GPU Shader Pass (Accent Highlight) */}
        <g transform="translate(534, 5)">
          <rect x="0.5" y="0.5" width="250" height="63" rx="13" fill="var(--sun-soft)" stroke="var(--sun)" strokeOpacity="0.45" />
          <rect x="12" y="12.5" width="38" height="38" rx="9" fill="var(--panel)" stroke="var(--sun)" strokeOpacity="0.35" />
          <rect x="23" y="23.5" width="16" height="16" rx="3" stroke="var(--sun-text)" strokeWidth="1.6" />
          <rect x="27.5" y="28" width="7" height="7" rx="1" fill="var(--sun-text)" />
          <path d="M27 19.5v4M35 19.5v4M27 39.5v4M35 39.5v4M19 27.5h4M19 35.5h4M39 27.5h4M39 35.5h4" stroke="var(--sun-text)" strokeWidth="1.4" strokeLinecap="round" />
          <text x="60" y="29" fill="var(--ink)" fontSize="13.5" fontWeight="700" fontFamily="var(--f-display)">
            1 Rust GPU pass
          </text>
          <text x="60" y="45.5" fill="var(--sun-text)" fontSize="11" fontWeight="600" fontFamily="var(--f-mono)">
            4.9% GPU · 2.4 ms
          </text>
        </g>

        {/* Flow Arrow 2 */}
        <g transform="translate(793, 36.5)">
          <path d="M0 0h20m-5-5 5 5-5 5" stroke="var(--faint)" strokeWidth="1.75" strokeLinecap="round" strokeLinejoin="round" />
        </g>

        {/* Node 4: Living Desktop */}
        <g transform="translate(822, 5)">
          <rect x="0.5" y="0.5" width="237" height="63" rx="13" fill="var(--panel)" stroke="var(--line)" />
          <rect x="12" y="12.5" width="38" height="38" rx="9" fill="var(--sunk)" stroke="var(--line)" />
          <path d="M19 32.5a12 12 0 0 1 24 0" stroke="var(--sun-text)" strokeWidth="1.5" strokeDasharray="2 2.5" strokeLinecap="round" />
          <circle cx="21" cy="29.5" r="2.2" fill="var(--band-night)" />
          <circle cx="26.5" cy="23" r="2.2" fill="var(--band-dawn)" />
          <circle cx="35.5" cy="23" r="2.2" fill="var(--band-day)" />
          <circle cx="41" cy="29.5" r="2.2" fill="var(--band-dusk)" />
          <path d="M19 38.5c2.5-1.8 5-1.8 7.5 0s5 1.8 7.5 0 5-1.8 7.5 0" stroke="var(--sun-text)" strokeWidth="1.5" strokeLinecap="round" />
          <text x="60" y="29" fill="var(--ink)" fontSize="13.5" fontWeight="700" fontFamily="var(--f-display)">
            Living desktop
          </text>
          <text x="60" y="45.5" fill="var(--muted)" fontSize="11" fontFamily="var(--f-mono)">
            Day cycle · Weather
          </text>
        </g>
      </svg>

      {/* Mobile compact 2×2 flow */}
      <svg className="hero-svg-mobile" viewBox="0 0 360 132" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
        <g transform="translate(0, 2)">
          <rect x="0.5" y="0.5" width="168" height="56" rx="11" fill="var(--panel)" stroke="var(--line)" />
          <rect x="9" y="12" width="32" height="32" rx="8" fill="var(--sunk)" stroke="var(--line)" />
          <circle cx="20" cy="23" r="2.2" fill="var(--sun)" />
          <path d="M14 36l5-5.5 4 3.8 4-4 8 5.7" stroke="var(--sun-text)" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" />
          <text x="49" y="26" fill="var(--ink)" fontSize="12.5" fontWeight="700" fontFamily="var(--f-display)">
            Still picture
          </text>
          <text x="49" y="41" fill="var(--muted)" fontSize="10" fontFamily="var(--f-mono)">
            4 times of day
          </text>
        </g>

        <path d="M176 30h8M180 26v8" stroke="var(--sun-text)" strokeWidth="1.8" strokeLinecap="round" />

        <g transform="translate(191, 2)">
          <rect x="0.5" y="0.5" width="168" height="56" rx="11" fill="var(--panel)" stroke="var(--line)" />
          <rect x="9" y="12" width="32" height="32" rx="8" fill="var(--sunk)" stroke="var(--line)" />
          <rect x="15" y="18" width="8.5" height="8.5" rx="2" fill="#e04848" />
          <rect x="26.5" y="18" width="8.5" height="8.5" rx="2" fill="#2dc5c5" />
          <rect x="15" y="29.5" width="8.5" height="8.5" rx="2" fill="#39b859" />
          <rect x="26.5" y="29.5" width="8.5" height="8.5" rx="2" fill="#3f76e6" />
          <text x="49" y="26" fill="var(--ink)" fontSize="12.5" fontWeight="700" fontFamily="var(--f-display)">
            Painted mask
          </text>
          <text x="49" y="41" fill="var(--muted)" fontSize="10" fontFamily="var(--f-mono)">
            Water · Trees
          </text>
        </g>

        <path d="M180 60v10m-3.5-3.5 3.5 3.5 3.5-3.5" stroke="var(--faint)" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" />

        <g transform="translate(0, 72)">
          <rect x="0.5" y="0.5" width="168" height="56" rx="11" fill="var(--sun-soft)" stroke="var(--sun)" strokeOpacity="0.45" />
          <rect x="9" y="12" width="32" height="32" rx="8" fill="var(--panel)" stroke="var(--sun)" strokeOpacity="0.35" />
          <rect x="18" y="21" width="14" height="14" rx="2.5" stroke="var(--sun-text)" strokeWidth="1.5" />
          <rect x="22" y="25" width="6" height="6" rx="1" fill="var(--sun-text)" />
          <text x="49" y="26" fill="var(--ink)" fontSize="12.5" fontWeight="700" fontFamily="var(--f-display)">
            1 GPU pass
          </text>
          <text x="49" y="41" fill="var(--sun-text)" fontSize="10" fontWeight="600" fontFamily="var(--f-mono)">
            4.9% · 2.4 ms
          </text>
        </g>

        <path d="M174 100h11m-3.5-3.5 3.5 3.5-3.5 3.5" stroke="var(--faint)" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" />

        <g transform="translate(191, 72)">
          <rect x="0.5" y="0.5" width="168" height="56" rx="11" fill="var(--panel)" stroke="var(--line)" />
          <rect x="9" y="12" width="32" height="32" rx="8" fill="var(--sunk)" stroke="var(--line)" />
          <circle cx="17" cy="26" r="2" fill="var(--band-night)" />
          <circle cx="22.5" cy="20.5" r="2" fill="var(--band-dawn)" />
          <circle cx="29.5" cy="20.5" r="2" fill="var(--band-day)" />
          <circle cx="35" cy="26" r="2" fill="var(--band-dusk)" />
          <path d="M15 35c2.2-1.6 4.4-1.6 6.6 0s4.4 1.6 6.6 0 4.4-1.6 6.6 0" stroke="var(--sun-text)" strokeWidth="1.5" strokeLinecap="round" />
          <text x="49" y="26" fill="var(--ink)" fontSize="12.5" fontWeight="700" fontFamily="var(--f-display)">
            Living scene
          </text>
          <text x="49" y="41" fill="var(--muted)" fontSize="10" fontFamily="var(--f-mono)">
            Sun · Weather
          </text>
        </g>
      </svg>
    </div>
  )
}
