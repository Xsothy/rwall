# Research: Living Wallpaper App Website Features & Community Building

**Research Date:** November 23, 2026  
**Purpose:** Identify best practices from similar applications to inform RWall website development  
**Apps Analyzed:** Wallpaper Engine, Lively Wallpaper, WinDynamicDesktop, Rainmeter

---

## Executive Summary

Living wallpaper applications succeed by building communities around user-generated content. The most successful apps offer:

1. **Easy content discovery** with visual galleries and one-click installation
2. **Low barriers to entry** for creators (simple formats, good documentation)
3. **Safety-first moderation** with graduated review processes
4. **Multiple monetization options** (donations, Patreon, optional paid content)
5. **Web previews** that let users try before installing

**Key Finding:** Lightweight, free apps like Lively Wallpaper compete successfully against paid options (Wallpaper Engine) by emphasizing performance, simplicity, and open-source community trust.

---

## Competitive Landscape

### Wallpaper Engine (Paid, $3.99 USD on Steam)

**Strengths:**
- Massive community library (1M+ items on Steam Workshop)
- Professional quality content distribution
- Advanced editor and scene creation tools
- Excellent performance optimization controls
- Multi-monitor support

**Website/Distribution Strategy:**
- Uses Steam Workshop for discovery and one-click subscribe
- Community ratings and tag-based filtering
- Thumbnail previews with metadata
- No separate website needed (Steam handles everything)

**What Users Say:**
- "Polished and works well but requires Steam"
- "Can feel like overkill for simple animated wallpapers"
- Performance intensive for older hardware

### Lively Wallpaper (Free, Open Source)

**Strengths:**
- Zero cost, fully open source (GPL-3.0)
- Supports videos, GIFs, web pages, shaders, Unity/Godot apps
- Native Windows 10/11 support
- Simple drag-and-drop interface
- Active GitHub community (18.5K+ stars)

**Website Strategy ([livelywallpaper.app](https://livelywallpaper.app)):**
- Clean, minimal website focused on features and download
- No built-in gallery or theme store (relies on GitHub community sharing)
- Documentation and guides
- Links to community resources (Reddit, GitHub discussions)

**Community Distribution:**
- Users share wallpapers via GitHub repos, Reddit, Discord
- No centralized moderation or curation
- Format: simple folder with files or ZIP archives

**What Users Say:**
- "Best free alternative to Wallpaper Engine"
- "Better performance than paid options"
- "Wish it had a built-in theme gallery"

### WinDynamicDesktop (Free, Open Source)

**Strengths:**
- Focused niche: time-of-day dynamic wallpapers
- Simple JSON theme format anyone can create
- Low resource usage
- Clear documentation for theme creators

**Website Strategy:**
- GitHub Wiki for all documentation
- Separate community theme site with curated gallery
- One-click import from ZIP files
- Submit-for-review process for community themes

**Theme Format (JSON):**
```json
{
  "displayName": "Theme Name",
  "imageFilename": "image_*.jpg",
  "imageCredits": "Creator Name",
  "dayImageList": [1, 2, 3],
  "nightImageList": [4, 5]
}
```

**What Works:**
- Simple format encourages community contributions
- Clear submission guidelines reduce bad content
- Curated approach maintains quality

### Rainmeter (Free, Open Source, Widgets)

**Strengths:**
- 15+ years of community trust
- Huge collection of free skins/widgets
- Active forums and Discord community
- Clear documentation for creators

**Distribution Strategy:**
- Multiple community sites (rainmeterhub.com, DeviantArt, etc.)
- No centralized store or moderation
- Relies on community reputation and manual searching
- .rmskin package format for easy installation

**Community Monetization:**
- Many creators use Patreon for premium skins
- Ko-fi donation links
- Some sell full suites on Gumroad
- Core app remains free

---

## Key Insights for RWall

### 1. Why Users Choose Lightweight Apps

Based on research and user comments:

✅ **Performance matters most**
- "Uses less than 2% CPU even with video wallpapers"
- "Doesn't slow down games or intensive apps"
- Automatic pause when fullscreen apps run

✅ **Simplicity wins**
- "Just drag and drop, it works"
- "No Steam account required"
- "Installs in 30 seconds"

✅ **Trust in open source**
- "I can see the code"
- "Free forever, no subscription trap"
- "Active development and bug fixes"

✅ **Privacy**
- "No telemetry or tracking"
- "Runs entirely offline"
- "My wallpapers stay on my PC"

**RWall's Advantage:** Already lightweight, no Steam dependency, privacy-first. Marketing should emphasize these strengths.

### 2. Content Distribution Models

Three successful approaches:

#### Model A: Centralized Store (Wallpaper Engine)
- **Pro:** Professional, easy discovery, revenue sharing possible
- **Con:** Requires significant infrastructure, moderation costs
- **Fit for RWall:** Too complex for Phase 1

#### Model B: Curated Community Gallery (WinDynamicDesktop)
- **Pro:** Quality control, manageable moderation, builds trust
- **Con:** Slower growth, review bottleneck
- **Fit for RWall:** ✅ **Recommended for Phase 1**

#### Model C: Decentralized Sharing (Lively, Rainmeter)
- **Pro:** Zero moderation, rapid growth, no liability
- **Con:** No quality control, hard to discover content, safety concerns
- **Fit for RWall:** Not recommended (users want curation)

### 3. Safety & Moderation Best Practices

From content moderation research:

**Graduated Review System:**
1. **Auto-approve:** Small file sizes (<5MB), no executable content
2. **Quick review (24h):** Standard theme packs, known uploaders
3. **Deep review (3-7 days):** First-time uploaders, complex packs
4. **Community reports:** Report button on every theme

**Technical Safeguards:**
- Max file size cap (30-50MB)
- Format validation (only format-1 packs)
- Virus scanning before publication
- R2 waiting folder with auto-delete after 14 days
- Rate limiting (3 uploads/day per user)

**Policy Requirements:**
- No copyrighted content without proof of rights
- No NSFW/violent content (family-friendly only)
- No executable files or scripts
- Original creator attribution required

### 4. One-Click Installation Flow

Best-in-class UX observed:

```
User Flow:
1. Browse website gallery → See thumbnail + preview GIF
2. Click "Add to RWall" → Confirmation dialog in app
3. App downloads from trusted CDN → Progress indicator
4. Validates pack format → Error handling
5. Installs and shows success → "Try it now" button
```

**Critical UX Lessons:**
- Always show preview before installing
- Never install without user confirmation
- Clear progress feedback during download
- Graceful error messages with help links
- One-click uninstall from app

### 5. Web Preview Technology

Options for "try before install":

**Option A: Static Screenshots**
- Easiest to implement
- No performance cost
- Doesn't show animation

**Option B: Video/GIF Previews**
- Shows animation
- Large file sizes
- Doesn't respond to user settings

**Option C: WebAssembly Live Preview** ✅ **Recommended**
- RWall already compiles to WASM (`crates/web`)
- Real-time rendering in browser
- User can adjust settings (time of day, weather, effects)
- Same code as desktop app = pixel-perfect preview
- No server cost (runs client-side)

**Implementation Path:**
1. Phase 1: Static thumbnails + short preview GIFs
2. Phase 2: Full WASM playground with live settings

### 6. Creator Incentives

How to encourage quality content:

**Non-Monetary:**
- Featured themes on homepage
- Creator profile pages with stats
- "Top Creator" badges
- Social sharing tools
- Portfolio showcase

**Monetary (Phase 3+):**
- Ko-fi / Patreon links on creator profiles
- Optional "tip the creator" button
- Premium theme marketplace (90/10 split)
- Sponsored theme contests

**Current State:** Most living wallpaper creators share freely and accept donations. Paid content is rare outside Steam Workshop.

---

## Recommended Implementation Phases

### Phase 1: Foundation (Weeks 1-4) - **UPDATE SYSTEM + BASIC GALLERY**

**Goal:** Make the site "fully live" with minimal viable community features

#### 1.1 Update System (In Progress) ✅
- `latest.json` with Ed25519 signatures
- One-click update from Settings
- What's new page
- Release checklist

#### 1.2 Theme Catalog
Create `catalog.json` generated from theme metadata:

```json
{
  "schema": 1,
  "updated": "2026-11-23T10:00:00Z",
  "themes": [
    {
      "id": "retro-seasons",
      "name": "Retro Seasons",
      "author": "Sothy",
      "description": "Four seasons in retro 80s style with dynamic day/night",
      "version": "1.0.0",
      "thumbnail": "https://s3.lorsothy.app/themes/retro-seasons/thumb.webp",
      "preview": "https://s3.lorsothy.app/themes/retro-seasons/preview.webm",
      "downloadUrl": "https://s3.lorsothy.app/themes/retro-seasons-1.0.0.zip",
      "size": 15728640,
      "sha256": "...",
      "minVersion": "0.8.0",
      "tags": ["nature", "seasons", "retro"],
      "featured": true,
      "downloads": 0,
      "rating": 0,
      "published": "2026-11-23"
    }
  ],
  "widgets": []
}
```

**Features:**
- Generated during site build (like `latest.json`)
- Versioned schema for backward compatibility
- Short cache time (1 hour)
- Signed with same update key

#### 1.3 Gallery Page on Website

**Layout:**
```
┌─────────────────────────────────────────────────────┐
│  🎨 RWall Theme Gallery                             │
│  Discover beautiful living wallpapers for your PC   │
├─────────────────────────────────────────────────────┤
│                                                     │
│  [🔍 Search]  [🏷️ All] [🌲 Nature] [🌃 Urban] ...  │
│                                                     │
│  ┌────────────┐  ┌────────────┐  ┌────────────┐   │
│  │  [Thumb]   │  │  [Thumb]   │  │  [Thumb]   │   │
│  │ Retro Day  │  │ Rain Storm │  │ Night City │   │
│  │ by Sothy   │  │ by John    │  │ by Sarah   │   │
│  │ ⭐⭐⭐⭐⭐    │  │ ⭐⭐⭐⭐      │  │ ⭐⭐⭐⭐⭐     │   │
│  │ 1.2k ⬇️    │  │ 850 ⬇️     │  │ 2.1k ⬇️    │   │
│  └────────────┘  └────────────┘  └────────────┘   │
│                                                     │
│  ... more themes ...                               │
└─────────────────────────────────────────────────────┘
```

**Click a theme:**
```
┌─────────────────────────────────────────────────────┐
│  ← Back to Gallery                                  │
├─────────────────────────────────────────────────────┤
│                                                     │
│  ┌─────────────────────┐                           │
│  │                     │  Retro Seasons             │
│  │   [Preview Image]   │  by Sothy                  │
│  │   or [Video Loop]   │                           │
│  │                     │  ⭐⭐⭐⭐⭐ (127 ratings)     │
│  └─────────────────────┘  2,145 downloads          │
│                                                     │
│  Four seasons with dynamic day/night transitions   │
│  in nostalgic 1980s retro style.                   │
│                                                     │
│  🏷️ nature, seasons, retro, day-night             │
│  📦 15 MB • Requires RWall 0.8.0+                  │
│                                                     │
│  [🎨 Add to RWall]  [📸 Screenshots]  [ℹ️ Details] │
│                                                     │
│  Screenshots:                                       │
│  [Gallery of 4-6 screenshots showing different     │
│   times and seasons]                               │
└─────────────────────────────────────────────────────┘
```

#### 1.4 "Add to RWall" Protocol

Register `rwall://` URL handler in installer:

**Installer code (Inno Setup):**
```pascal
[Registry]
Root: HKCU; Subkey: "Software\Classes\rwall"; ValueType: string; ValueName: ""; ValueData: "URL:RWall Theme"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\rwall"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\rwall\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\rwall.exe"" ""--install-theme=%1"""
```

**URL format:**
```
rwall://install?id=retro-seasons&v=1.0.0
```

**App handles it:**
1. Parses URL parameters
2. Fetches theme metadata from `catalog.json`
3. Shows confirmation dialog with preview
4. Downloads from verified R2 URL only
5. Validates size and SHA-256
6. Imports as format-1 pack
7. Shows success + "Apply now?" button

**Safety rules:**
- Always confirm before download
- Only download from `https://s3.lorsothy.app`
- Reject if SHA-256 doesn't match
- Reject if pack is invalid format-1
- Clear error messages

#### 1.5 Settings "Get More" Page

Add gallery browser inside Settings app:

```
Settings → Pictures → Get More Themes
```

Shows same gallery as website, but embedded in app. Uses Tauri webview to load gallery page.

**Benefits:**
- No separate browser window
- Native feel
- Same confirmation flow

### Phase 2: Community Growth (Weeks 5-8) - **UPLOADS + ENGAGEMENT**

#### 2.1 Theme Submission System

**Upload page on website:**
```
┌─────────────────────────────────────────────────────┐
│  📤 Submit Your Theme                               │
├─────────────────────────────────────────────────────┤
│                                                     │
│  Theme Name:          [                   ]        │
│  Description:         [                   ]        │
│  Tags:                [                   ]        │
│                                                     │
│  Theme Pack (.zip):   [Choose File] (max 30 MB)   │
│  Thumbnail (.webp):   [Choose File] (512x512)     │
│  Preview Video:       [Choose File] (optional)     │
│                                                     │
│  Your Name/Handle:    [                   ]        │
│  Contact (optional):  [                   ]        │
│                                                     │
│  ☑️ I created this theme or have permission        │
│  ☑️ No copyrighted content                         │
│  ☑️ Family-friendly (no NSFW)                      │
│                                                     │
│  [📤 Submit for Review]                            │
│                                                     │
│  Your theme will be reviewed within 3-7 days.      │
│  You'll receive an email when it's published.      │
└─────────────────────────────────────────────────────┘
```

**Backend (Cloudflare Workers):**
1. Upload to hidden R2 bucket: `/waiting/{uuid}/`
2. Auto-delete after 14 days if not approved
3. Send notification to owner
4. Owner reviews and approves/rejects
5. If approved, moves to public bucket
6. Triggers site rebuild to update `catalog.json`

**Rate Limiting:**
- 3 submissions per day per IP
- 10 submissions per month per email
- Cloudflare Workers KV tracks limits

#### 2.2 Community Ratings & Reviews

**Features:**
- 5-star rating (requires installed RWall to vote)
- Optional text review (moderated)
- "Report" button for inappropriate content
- Sort by: Popular, Recent, Top Rated

**Vote verification:**
- Themes can send anonymous vote (no account needed)
- RWall generates anonymous voter ID (hash of machine info)
- One vote per theme per machine
- Stored in Cloudflare D1 (SQL)

#### 2.3 Web Theme Playground

**Interactive WASM preview:**
```
┌─────────────────────────────────────────────────────┐
│  🎮 Try RWall in Your Browser                       │
├─────────────────────────────────────────────────────┤
│                                                     │
│  ┌──────────────────────────────────┐              │
│  │                                  │  Settings:   │
│  │     [WASM Canvas Rendering]      │              │
│  │      Live Preview of Theme       │  Time: ☀️🌙  │
│  │                                  │  Weather: 🌧️ │
│  │                                  │  Wind: ━━●━   │
│  └──────────────────────────────────┘  Effects: ✓  │
│                                                     │
│  [⬇️ Download RWall] to use this on your desktop   │
└─────────────────────────────────────────────────────┘
```

**Technical:**
- Uses existing `crates/web` WASM build
- Loads theme pack from R2
- Real-time settings changes
- Same rendering as desktop
- Mobile-friendly

**Marketing benefit:** Try before installing builds trust

#### 2.4 Creator Profiles

Simple creator pages:

```
rwall.lorsothy.app/creators/sothy

Sothy's Themes (8 themes, 12.5k downloads)

[Profile pic or avatar]

"I make retro-style living wallpapers inspired by 80s aesthetics."

☕ Support me: [Ko-fi] [Patreon]
🌐 Website: [lorsothy.com]

Themes:
- Retro Seasons (⭐⭐⭐⭐⭐, 2.1k downloads)
- Neon Nights (⭐⭐⭐⭐, 1.8k downloads)
...
```

### Phase 3: Advanced Features (Weeks 9-12) - **POLISH + MONETIZATION**

#### 3.1 Usage Statistics (Anonymous)

**First-run opt-in:**
```
┌─────────────────────────────────────────────────────┐
│  Help Improve RWall                                 │
├─────────────────────────────────────────────────────┤
│                                                     │
│  Send anonymous usage statistics to help us         │
│  understand which themes and features are most      │
│  popular?                                           │
│                                                     │
│  What's collected:                                  │
│  • Theme usage frequency                            │
│  • Performance metrics (FPS, CPU %)                 │
│  • Feature usage (widgets, effects)                 │
│  • Windows version and hardware specs               │
│                                                     │
│  What's NOT collected:                              │
│  • Your name, IP, or any personal info              │
│  • Screenshots or theme customizations              │
│  • File paths or system information                 │
│                                                     │
│  You can change this anytime in Settings.           │
│                                                     │
│  [Yes, Help Improve] [No Thanks]                    │
└─────────────────────────────────────────────────────┘
```

**Respects:**
- Do Not Track header
- Global Privacy Control
- Never sends before user approves
- Settings toggle to disable
- Anonymous IDs only (hashed machine ID)

**Uses existing stats service:**
- Already built in `server/stats`
- Postgres + Drizzle
- Add tables for theme/widget events

**Website displays:**
- Real performance numbers
- Most popular themes
- Hardware compatibility stats

#### 3.2 Premium Marketplace (Optional)

**Model:**
- Most themes free (90%+)
- Creators can mark themes as "Pay What You Want" ($0 minimum)
- Or fixed price ($1-10 range)
- RWall takes 10% processing fee
- Creator keeps 90%

**Payment:**
- Stripe integration
- One-time purchases (no subscriptions)
- Buyer owns theme forever
- Can re-download anytime

**Why this works:**
- Low prices encourage support
- Most free content keeps community healthy
- Creators earn something for effort
- Sustainable without ads

#### 3.3 Theme Creation Tools

**Web-based mask painter:**
- Upload wallpaper image
- Paint regions: trees, bushes, water, etc.
- Preview sway/rain effects in real-time
- Export as format-1 pack
- Download or upload to gallery

**Widget playground:**
- Test widgets in browser (wasmi WASM)
- Safe sandboxed environment
- See widget behavior without installing
- Share widget URLs

**Shared documentation:**
- One source for help text
- Same docs in app and website
- API reference for widget developers
- Video tutorials

---

## Priority Features Matrix

| Feature | Phase | Effort | Impact | Priority |
|---------|-------|--------|--------|----------|
| Update system | 1 | High | Critical | P0 (In progress) |
| catalog.json | 1 | Low | High | P0 |
| Gallery page | 1 | Medium | High | P0 |
| rwall:// protocol | 1 | Medium | High | P0 |
| Get More in Settings | 1 | Low | Medium | P1 |
| Theme submissions | 2 | High | High | P1 |
| Ratings & reviews | 2 | Medium | Medium | P2 |
| WASM playground | 2 | High | High | P1 |
| Creator profiles | 2 | Low | Medium | P2 |
| Usage stats opt-in | 3 | Medium | Medium | P2 |
| Premium marketplace | 3 | High | Low | P3 |
| Mask painter | 3 | Very High | Medium | P3 |
| Widget playground | 3 | High | Low | P3 |

---

## Technical Architecture Diagram

```
┌─────────────────────────────────────────────────────────────────┐
│                        USER'S BROWSER                           │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  rwall.lorsothy.app (Astro SSG + React)                        │
│  ┌────────────────┐  ┌────────────────┐  ┌──────────────┐     │
│  │  Gallery       │  │  Theme Detail  │  │  Playground  │     │
│  │  - Thumbnails  │  │  - Preview     │  │  - WASM      │     │
│  │  - Filters     │  │  - Add to RWall│  │  - Live Edit │     │
│  │  - Search      │  │  - Ratings     │  │              │     │
│  └────────────────┘  └────────────────┘  └──────────────┘     │
│           │                   │                   │            │
│           ▼                   ▼                   ▼            │
│  ┌──────────────────────────────────────────────────────┐     │
│  │  Fetches catalog.json (CDN cached)                   │     │
│  └──────────────────────────────────────────────────────┘     │
└─────────────────────────────────────────────────────────────────┘
                              │
                              │ HTTPS
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                    CLOUDFLARE CDN + R2                          │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  /update/latest.json (signed, 5min cache)                      │
│  /update/latest.json.sig                                       │
│                                                                 │
│  /catalog/catalog.json (signed, 1hr cache)                     │
│  /catalog/catalog.json.sig                                     │
│                                                                 │
│  R2 Buckets:                                                   │
│  ┌──────────────────┐  ┌──────────────────┐                   │
│  │ /themes/         │  │ /waiting/        │                   │
│  │ (public)         │  │ (hidden)         │                   │
│  │ - Theme ZIPs     │  │ - Pending review │                   │
│  │ - Thumbnails     │  │ - Auto-delete    │                   │
│  │ - Previews       │  │   after 14 days  │                   │
│  └──────────────────┘  └──────────────────┘                   │
│                                                                 │
│  Cloudflare Workers:                                           │
│  - Upload handler (rate limiting, validation)                  │
│  - Vote counter (D1 database)                                  │
│  - Download tracker                                            │
└─────────────────────────────────────────────────────────────────┘
                              │
                              │ rwall:// protocol
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                      USER'S DESKTOP                             │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  rwall.exe (Rust + wgpu)                                       │
│  - Checks latest.json daily                                    │
│  - Verifies signatures                                         │
│  - Downloads updates                                           │
│  - Handles rwall:// URLs                                       │
│                                                                 │
│  rwall-settings.exe (Tauri + Svelte)                           │
│  - Updates page                                                │
│  - Get More Themes (embedded webview → gallery)                │
│  - Theme confirmation dialogs                                  │
│  - What's new page                                             │
└─────────────────────────────────────────────────────────────────┘
```

---

## Security & Trust Model

### Content Security

1. **Source trust:** Only download from `https://s3.lorsothy.app`
2. **Integrity checks:** SHA-256 hash verification before import
3. **Signature verification:** Ed25519 signatures on all manifests
4. **Format validation:** Only accept format-1 packs (no executables)
5. **Size limits:** Reject > 50MB (prevents abuse)

### User Privacy

1. **No tracking:** No cookies, no analytics by default
2. **Opt-in stats:** Ask once, respect DNT/GPC
3. **Anonymous IDs:** Hashed machine ID, no IP logging
4. **Local first:** All settings stay on user's PC
5. **No accounts:** Use RWall without signing up

### Creator Safety

1. **Review queue:** All first-time uploads reviewed by owner
2. **Report system:** Community can flag inappropriate content
3. **Quick takedown:** Remove themes within 24h of verified report
4. **Ban system:** IP ban for repeated violations
5. **Legal protection:** Clear TOS, DMCA process

---

## Marketing & Community Building

### Launch Strategy (Phase 1)

**Week 1-2:**
1. Release 0.8.0 with update system
2. Announce on existing channels (Telegram)
3. Seed gallery with 5-10 quality themes
4. Create showcase video for homepage

**Week 3-4:**
1. Submit to: Reddit r/Windows11, r/Rainmeter
2. Post on: HackerNews, ProductHunt
3. Email tech bloggers (ghacks.net, etc.)
4. GitHub trending (open source angle)

**Messaging:**
- "Lightweight living wallpapers for Windows"
- "Free, open source alternative to Wallpaper Engine"
- "Privacy-first, no tracking"
- "Uses less than 2% CPU"

### Community Channels

**Recommended:**
1. **Discord server** - for real-time support and community
2. **GitHub Discussions** - for technical questions and feature requests
3. **Subreddit r/rwall** - for community sharing
4. **Twitter/X @rwall_app** - for updates and showcases

**Content Ideas:**
- Weekly theme showcase
- Creator spotlights
- Behind-the-scenes development
- Performance tips
- Theme creation tutorials

### Growth Tactics

**Organic:**
- SEO optimization ("free wallpaper engine alternative")
- YouTube tutorials by tech channels
- Reddit mentions and word-of-mouth
- Open source credibility

**Paid (Future):**
- Google Ads for "wallpaper engine alternative"
- Sponsor tech YouTubers for reviews
- ProductHunt featured placement

**Partnerships:**
- Cross-promotion with Rainmeter, Lively communities
- Featured on "awesome Windows apps" lists
- Microsoft Store listing (future)

---

## Success Metrics

### Phase 1 (Weeks 1-4)

- ✅ 0.8.0 released with update system
- ✅ Gallery live with 10+ themes
- ✅ rwall:// protocol working
- 🎯 500 active installs
- 🎯 50 theme downloads
- 🎯 5 community-submitted themes

### Phase 2 (Weeks 5-8)

- 🎯 2,000 active installs
- 🎯 500 theme downloads
- 🎯 20 community themes
- 🎯 Discord server with 100 members
- 🎯 5 creator profiles

### Phase 3 (Weeks 9-12)

- 🎯 5,000 active installs
- 🎯 2,000 theme downloads
- 🎯 50 community themes
- 🎯 10% opt-in to usage stats
- 🎯 First paid themes (if implemented)

---

## Budget & Resources

### Phase 1 (Minimal Cost)

- **Domain:** Already owned (rwall.lorsothy.app)
- **Hosting:** Cloudflare Pages (free tier)
- **R2 Storage:** $0.015/GB/month (~$5/month for 300GB)
- **Workers:** Free tier (100k requests/day)
- **Total:** ~$5-10/month

### Phase 2 (Moderate Growth)

- **R2 Storage:** ~$20/month (1TB)
- **Workers:** May need paid tier ($5/month)
- **Email service:** Mailgun/Sendgrid (~$10/month)
- **Total:** ~$35-50/month

### Phase 3 (Scaling)

- **R2 Storage:** ~$50/month (3TB)
- **Workers/D1:** ~$20/month
- **Email:** ~$20/month
- **Stripe fees:** 2.9% + 30¢ per transaction
- **Total:** ~$90-120/month

**Revenue offset (if monetization enabled):**
- 1,000 active users × 1% conversion × $3 average = $30/month
- Donations via Ko-fi/Patreon: $20-100/month
- Net cost: $0-70/month

---

## Risk Assessment

### Technical Risks

| Risk | Probability | Impact | Mitigation |
|------|------------|--------|------------|
| R2 storage costs spike | Low | Medium | Set up billing alerts, monthly cap |
| DMCA copyright claims | Medium | High | Clear TOS, quick takedown process |
| Malicious theme uploads | Medium | High | Review queue, format validation |
| CDN bandwidth abuse | Low | Medium | Cloudflare rate limiting |
| Update system bugs | Medium | Critical | Staged rollout, manual override |

### Community Risks

| Risk | Probability | Impact | Mitigation |
|------|------------|--------|------------|
| Low quality submissions | High | Medium | Curated gallery, review process |
| Spam/inappropriate content | Medium | High | Moderation, report system |
| Creator disputes | Low | Medium | Clear attribution policy |
| Negative feedback on themes | High | Low | Allow creator responses |

### Business Risks

| Risk | Probability | Impact | Mitigation |
|------|------------|--------|------------|
| Competing apps copy features | High | Low | Open source is differentiator |
| Steam Workshop dominance | High | Medium | Focus on lightweight/free angle |
| Hosting costs exceed budget | Low | Medium | Generous free tier, gradual scaling |
| Legal liability for UGC | Low | High | Safe harbor provisions, TOS |

---

## Conclusion & Next Steps

### Phase 1 Immediate Actions

1. ✅ **Complete update system** (in progress by Kiro delegate)
2. 📋 **Create catalog.json schema and generator**
3. 📋 **Build gallery page on website**
4. 📋 **Implement rwall:// protocol handler**
5. 📋 **Add "Get More" to Settings**
6. 📋 **Seed gallery with 10 initial themes**

### Success Criteria for Phase 1

A "fully live" website means:
- ✅ Users can discover themes without installing
- ✅ One-click install from browser
- ✅ Automatic updates work reliably
- ✅ Gallery shows real download/rating stats
- ✅ Clear path for community contributions

### Key Decisions Needed

1. **Theme submission process:** Manual review or auto-approve with reports?
   - **Recommendation:** Manual for first 50 themes, then auto-approve trusted creators
   
2. **Monetization:** Enable paid themes in Phase 3?
   - **Recommendation:** Start free-only, add optional PWYW in Phase 3
   
3. **Community platform:** Discord, Reddit, or both?
   - **Recommendation:** Start with GitHub Discussions, add Discord at 1k users
   
4. **WASM playground:** Phase 1 or Phase 2?
   - **Recommendation:** Phase 2 (after basic gallery works)

---

## References & Sources

Research sources cited:
- [Wallpaper Engine Official Site](https://wallpaperengine.io/)
- [Lively Wallpaper](https://livelywallpaper.app/)
- [WinDynamicDesktop GitHub](https://github.com/t1m0thyj/WinDynamicDesktop)
- [Rainmeter Hub](https://rainmeterhub.com/)
- Content moderation research from Checkstep and Wray Castle
- Steam Workshop documentation
- Windows 11 Themes Hub coverage
- Multiple user reviews and community feedback

---

**Document prepared by:** Kiro AI Research Agent  
**Review status:** Draft for owner review  
**Next update:** After owner feedback and Phase 1 completion
