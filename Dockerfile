# syntax=docker/dockerfile:1

FROM node:24-bookworm-slim AS frontend

WORKDIR /app

COPY package.json package-lock.json ./
RUN npm ci

COPY resources ./resources
COPY public ./public
COPY docs ./docs
COPY vite.config.ts tsconfig.json ./
RUN npm run build

FROM rust:1.100-bookworm AS backend

WORKDIR /app

COPY Cargo.toml Cargo.lock build.rs rustfmt.toml ./
COPY src ./src
COPY database ./database
RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime

WORKDIR /app

COPY --from=backend /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=backend /app/target/release/naba-gallery ./naba-gallery
COPY --from=frontend /app/public ./public
COPY --from=frontend /app/resources/views ./resources/views
COPY deploy/entrypoint.sh /usr/local/bin/naba-gallery-entrypoint

RUN chmod +x /usr/local/bin/naba-gallery-entrypoint \
    && mkdir -p storage/app/public storage/logs

ENV SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000

EXPOSE 8000

ENTRYPOINT ["/usr/local/bin/naba-gallery-entrypoint"]
CMD ["web"]
