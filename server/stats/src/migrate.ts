// Applies the migrations in drizzle/ (run on deploy, as the rwall_stats user):
//   sudo -u rwall_stats npm run db:migrate
import { fileURLToPath } from 'node:url'
import { migrate } from 'drizzle-orm/node-postgres/migrator'
import { db, pool } from './db.ts'

await migrate(db, { migrationsFolder: fileURLToPath(new URL('../drizzle', import.meta.url)) })
console.log('migrations applied')
await pool.end()
