import { drizzle } from 'drizzle-orm/node-postgres'
import pg from 'pg'
import * as schema from './schema.ts'

// Local socket + peer auth: the OS user (rwall_stats) is the database role, no password.
export const pool = new pg.Pool({
  host: process.env.PGHOST ?? '/var/run/postgresql',
  database: process.env.PGDATABASE ?? 'rwall_stats',
  max: 4,
})
pool.on('error', (err) => console.error('pool error:', err.message))

export const db = drizzle(pool, { schema })
