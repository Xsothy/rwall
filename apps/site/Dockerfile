# rwall.lorsothy.app in a container (Dokploy). Build context: the repo root (the wasm preview needs
# crates/web + crates/core and the whole Cargo workspace). Dockerfile: apps/site/Dockerfile.
#   stage build: Node 22 + Rust (wasm32 target, wasm-bindgen-cli matching Cargo.lock) -> npm run site:build
#   final:       nginx serving apps/site/dist/client with the same rules the host vhost had,
#                and /api/e proxied (rate limited) to the rwall-stats service.
FROM node:22-bookworm AS build
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo PATH=/usr/local/cargo/bin:$PATH
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable --target wasm32-unknown-unknown
ARG WASM_BINDGEN_VERSION=0.2.130
RUN cargo install wasm-bindgen-cli --version ${WASM_BINDGEN_VERSION} --locked && rm -rf /usr/local/cargo/registry
WORKDIR /src
COPY apps/site/package.json apps/site/package-lock.json apps/site/
RUN npm ci --prefix apps/site
COPY . .
# The prerenderer fetches its own vite preview server at http://localhost; in the build sandbox
# localhost can resolve to ::1 for the server but 127.0.0.1 for fetch, so pin IPv4 first.
ENV NODE_OPTIONS=--dns-result-order=ipv4first
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    npm run site:build && rm -rf apps/site/dist/server

FROM nginx:1.28-alpine
RUN rm /etc/nginx/conf.d/default.conf /usr/share/nginx/html/*
COPY apps/site/docker/nginx.conf /etc/nginx/conf.d/rwall.conf
COPY --from=build /src/apps/site/dist/client /usr/share/nginx/html
EXPOSE 80
