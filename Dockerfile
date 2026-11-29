# Stage 1: Compilation
FROM rust:slim-bookworm AS builder

WORKDIR /app

# Mise en cache des dépendances Cargo
COPY Cargo.toml Cargo.lock ./
RUN mkdir src \
    && echo "pub fn _dummy() {}" > src/lib.rs \
    && echo "fn main() {}" > src/main.rs \
    && cargo build --release \
    && rm -rf src

# Compilation du code réel
COPY src ./src
RUN touch src/lib.rs src/main.rs \
    && cargo build --release

# Stage 2: Image d'exécution minimale
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home --shell /usr/sbin/nologin appuser

COPY --from=builder /app/target/release/TodoList /usr/local/bin/TodoList

USER appuser

ENV PORT=3000
EXPOSE 3000

ENTRYPOINT ["/usr/local/bin/TodoList"]
