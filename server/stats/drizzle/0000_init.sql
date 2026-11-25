CREATE TYPE "public"."device" AS ENUM('phone', 'tablet', 'desktop');--> statement-breakpoint
CREATE TYPE "public"."event_type" AS ENUM('page_view', 'theme_view', 'theme_slot', 'download');--> statement-breakpoint
CREATE TABLE "events" (
	"id" bigserial PRIMARY KEY NOT NULL,
	"at" timestamp with time zone DEFAULT now() NOT NULL,
	"type" "event_type" NOT NULL,
	"path" text NOT NULL,
	"target" text,
	"detail" text,
	"referrer" text,
	"country" char(2),
	"device" "device",
	"visit" text
);
--> statement-breakpoint
CREATE INDEX "events_at_idx" ON "events" USING btree ("at");--> statement-breakpoint
CREATE INDEX "events_type_target_idx" ON "events" USING btree ("type","target");--> statement-breakpoint
CREATE VIEW "public"."daily" AS (select (date_trunc('day', "at"))::date as "day", "type", "target", count(*)::int as "events", count(distinct "visit")::int as "visits" from "events" group by 1, 2, 3);--> statement-breakpoint
CREATE VIEW "public"."totals" AS (select "type", "target", count(*)::int as "events", count(distinct "visit")::int as "visits", min("at") as "first_at", max("at") as "last_at" from "events" group by "events"."type", "events"."target");