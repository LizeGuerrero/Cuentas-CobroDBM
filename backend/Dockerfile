# ── Etapa 1: Build ────────────────────────────────────────────
FROM rust:1.88-slim-bookworm AS builder

RUN apt-get update && apt-get install -y \
    pkg-config libssl-dev libpq-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

ENV SQLX_OFFLINE=true

# Copiar cache de sqlx primero
COPY .sqlx ./.sqlx

# Caché de dependencias
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs
RUN cargo build --release --bin server 2>/dev/null || true
RUN rm -rf src

# Compilar código real
COPY src ./src
RUN touch src/main.rs && cargo build --release --bin server

# ── Etapa 2: Runtime ──────────────────────────────────────────
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates libssl3 libpq5 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/server ./server

EXPOSE 8080
CMD ["./server"]
