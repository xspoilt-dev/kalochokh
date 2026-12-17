# syntax=docker/dockerfile:1
FROM rust:1.99-trixie AS backend
ARG CARGO_BUILD_JOBS
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && touch src/lib.rs && printf 'fn main() {}\n' > src/main.rs \
    && cargo build --release --locked --bin kalochokh \
    && cargo clean --release -p kalochokh
COPY build.rs ./
COPY database database
COPY src src
RUN cargo build --release --locked --bin kalochokh && strip -o /kalochokh target/release/kalochokh

FROM node:24-trixie-slim AS frontend
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci --no-audit --no-fund
COPY resources resources
COPY public public
COPY tsconfig.json vite.config.ts ./
RUN npm run build:ssr && npm prune --omit=dev

FROM node:24-trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl libsqlite3-0 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=frontend /app/node_modules node_modules
COPY --from=frontend /app/bootstrap/ssr bootstrap/ssr
COPY --from=frontend /app/public public
COPY package.json ./
COPY resources/views resources/views
COPY database database
COPY --from=backend /kalochokh /usr/local/bin/kalochokh
COPY --chmod=755 deploy/runtime.sh /usr/local/bin/runtime
RUN mkdir -p storage/app/public storage/framework storage/logs && chown -R node:node storage
USER node
CMD ["runtime", "web"]
