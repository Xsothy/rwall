# rwall-stats in a container (Dokploy). Build context: server/stats.
# Applies pending Drizzle migrations, then serves POST /api/e on $HOST:$PORT.
# Connection comes from the libpq-style env node-postgres reads: PGHOST, PGPORT, PGDATABASE, PGUSER, PGPASSWORD.
FROM node:22-alpine
ENV NODE_ENV=production HOST=0.0.0.0 PORT=8177
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci --omit=dev && npm cache clean --force
COPY src ./src
COPY drizzle ./drizzle
USER node
EXPOSE 8177
CMD ["sh", "-c", "node src/migrate.ts && exec node src/server.ts"]
