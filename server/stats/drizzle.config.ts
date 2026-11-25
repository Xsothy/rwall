import { defineConfig } from 'drizzle-kit'

// `npm run db:generate` only reads the schema; it needs no database connection.
export default defineConfig({
  dialect: 'postgresql',
  schema: './src/schema.ts',
  out: './drizzle',
})
