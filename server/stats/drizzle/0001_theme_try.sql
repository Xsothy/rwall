ALTER TYPE "public"."event_type" ADD VALUE 'theme_try';--> statement-breakpoint
CREATE VIEW "public"."theme_stats" AS (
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
    from "events"
    where type::text in ('theme_view', 'theme_try', 'download')
  ) e
  where theme is not null
  group by theme
);