# Multi-stage Docker build for worldbox-server (authoritative multiplayer world engine)
FROM rust:1-bookworm AS builder

WORKDIR /app

# Copy workspace manifests & sources (only worldbox-core + worldbox-server are compiled)
COPY Cargo.toml Cargo.lock ./
COPY crates/worldbox-core ./crates/worldbox-core
COPY crates/worldbox-server ./crates/worldbox-server
COPY crates/worldbox-game/Cargo.toml ./crates/worldbox-game/Cargo.toml
COPY supabase ./supabase

# Stub worldbox-game lib/main so workspace Cargo.toml parses cleanly without compiling Bevy
RUN mkdir -p crates/worldbox-game/src && echo "fn main() {}" > crates/worldbox-game/src/main.rs

RUN cargo build --release --package worldbox-server --bin worldbox-server

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/worldbox-server /app/worldbox-server
COPY web /app/web

ENV PORT=8080
EXPOSE 8080

CMD ["/app/worldbox-server", "/app/web"]
