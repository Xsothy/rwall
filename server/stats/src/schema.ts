// The rwall_stats database, as Drizzle tables and views.
// Change it here, then `npm run db:generate` to write a new migration into drizzle/.

import { sql } from 'drizzle-orm'
import { bigserial, char, index, integer, pgEnum, pgTable, pgView, text, timestamp } from 'drizzle-orm/pg-core'

export const EVENT_TYPES = ['page_view', 'theme_view', 'theme_slot', 'download', 'theme_try'] as const
export const DEVICES = ['phone', 'tablet', 'desktop'] as const

export const eventType = pgEnum('event_type', EVENT_TYPES)
export const device = pgEnum('device', DEVICES)

/** One anonymous usage event. The IP address and user agent are never stored. */
export const events = pgTable(
  'events',
  {
    id: bigserial('id', { mode: 'number' }).primaryKey(),
    at: timestamp('at', { withTimezone: true }).notNull().defaultNow(),
    type: eventType('type').notNull(),
    /** page it happened on, e.g. /themes */
    path: text('path').notNull(),
    /** theme id (theme_view, theme_slot, theme_try), or the downloaded file name */
    target: text('target'),
    /** theme_slot: dawn|day|dusk|night; download: installer|theme|widget */
    detail: text('detail'),
    /** page_view only: host of another site that linked here */
    referrer: text('referrer'),
    /** from Cloudflare's CF-IPCountry header */
    country: char('country', { length: 2 }),
    device: device('device'),
    /** random per-tab id (sessionStorage), not a cookie */
    visit: text('visit'),
  },
  (t) => [index('events_at_idx').on(t.at), index('events_type_target_idx').on(t.type, t.target)],
)

export type NewEvent = typeof events.$inferInsert

/** Events and distinct visits per day, type and target. */
export const daily = pgView('daily').as((qb) =>
  qb
    .select({
      day: sql<string>`(date_trunc('day', ${events.at}))::date`.as('day'),
      type: events.type,
      target: events.target,
      events: sql<number>`count(*)::int`.as('events'),
      visits: sql<number>`count(distinct ${events.visit})::int`.as('visits'),
    })
    .from(events)
    .groupBy(sql`1, 2, 3`),
)

/** All-time events and distinct visits per type and target. */
export const totals = pgView('totals').as((qb) =>
  qb
    .select({
      type: events.type,
      target: events.target,
      events: sql<number>`count(*)::int`.as('events'),
      visits: sql<number>`count(distinct ${events.visit})::int`.as('visits'),
      firstAt: sql<string>`min(${events.at})`.as('first_at'),
      lastAt: sql<string>`max(${events.at})`.as('last_at'),
    })
    .from(events)
    .groupBy(events.type, events.target),
)

/**
 * Per theme, all time: card views, live tries (/themes/<id>/try) and pack downloads, each as
 * events and as distinct visits. A download's theme comes from its file name
 * (rwall-theme-<id>-<x.y.z>.zip). The type is compared as text, so this view can be created in
 * the same migration that adds 'theme_try' to the enum.
 */
export const themeStats = pgView('theme_stats', {
  theme: text('theme'),
  views: integer('views'),
  viewVisits: integer('view_visits'),
  tries: integer('tries'),
  tryVisits: integer('try_visits'),
  downloads: integer('downloads'),
  downloadVisits: integer('download_visits'),
}).as(sql`
  select theme,
    (count(*) filter (where kind = 'theme_view'))::int as views,
    (count(distinct visit) filter (where kind = 'theme_view'))::int as view_visits,
    (count(*) filter (where kind = 'theme_try'))::int as tries,
    (count(distinct visit) filter (where kind = 'theme_try'))::int as try_visits,
    (count(*) filter (where kind = 'download'))::int as downloads,
    (count(distinct visit) filter (where kind = 'download'))::int as download_visits
  from (
    select type::text as kind, visit,
      case when type::text = 'download'
        then substring(target from '^rwall-theme-(.+)-[0-9]+[.][0-9]+[.][0-9]+[.]zip$')
        else target end as theme
    from ${events}
    where type::text in ('theme_view', 'theme_try', 'download')
  ) e
  where theme is not null
  group by theme
`)
